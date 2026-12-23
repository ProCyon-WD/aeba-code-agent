use crate::{
    __private::{Factory, Header, Prepared},
    Error, Result,
};
use std::{
    path::{Path, PathBuf},
    sync::{Arc, Mutex},
};

pub(crate) fn runtime_library() -> Result<PathBuf> {
    #[cfg(windows)]
    let path = {
        #[link(name = "kernel32")]
        unsafe extern "system" {
            fn GetModuleHandleExW(
                flags: u32,
                address: *const u16,
                module: *mut *mut std::ffi::c_void,
            ) -> i32;
            fn GetModuleFileNameW(module: *mut std::ffi::c_void, name: *mut u16, size: u32) -> u32;
        }
        let mut module = std::ptr::null_mut();
        // FROM_ADDRESS and UNCHANGED_REFCOUNT: resolve the actual Core data anchor.
        if unsafe {
            GetModuleHandleExW(
                6,
                cordis_rs::loader::__runtime_identity() as *const u16,
                &mut module,
            )
        } == 0
        {
            return Err(Error::new(std::io::Error::last_os_error()));
        }
        let mut buffer = vec![0u16; 32768];
        let length =
            unsafe { GetModuleFileNameW(module, buffer.as_mut_ptr(), buffer.len() as u32) };
        if length == 0 || length as usize >= buffer.len() {
            return Err(Error::new("cannot resolve the loaded Core library"));
        }
        PathBuf::from(String::from_utf16(&buffer[..length as usize]).map_err(Error::new)?)
    };
    #[cfg(unix)]
    let path = {
        let mut info: libc::Dl_info = unsafe { std::mem::zeroed() };
        if unsafe {
            libc::dladdr(
                cordis_rs::loader::__runtime_identity() as *const _,
                &mut info,
            )
        } == 0
            || info.dli_fname.is_null()
        {
            return Err(Error::new("cannot resolve the loaded Core library"));
        }
        PathBuf::from(
            unsafe { std::ffi::CStr::from_ptr(info.dli_fname) }
                .to_string_lossy()
                .into_owned(),
        )
    };
    #[cfg(not(any(unix, windows)))]
    return Err(Error::new("native HMR is unsupported on this platform"));
    #[cfg(any(unix, windows))]
    {
        let path = path.canonicalize().map_err(Error::new)?;
        if path
            == std::env::current_exe()
                .map_err(Error::new)?
                .canonicalize()
                .map_err(Error::new)?
        {
            return Err(Error::new(
                "native HMR requires a managed host built with cargo rustc -- -C prefer-dynamic; this host links Core statically",
            ));
        }
        Ok(path)
    }
}

// Raw Arc snapshots and errors can outlive disposal. Keep code mapped until
// process exit rather than unmapping underneath their Rust drop glue/vtables.
// Bound growth explicitly; resources and callable registrations still retire.
const DEFAULT_IMAGE_LIMIT: usize = 512;
struct ImageRegistry<T> {
    limit: usize,
    images: Vec<(PathBuf, T)>,
}
impl<T> ImageRegistry<T> {
    fn set_limit(&mut self, limit: usize) -> Result<()> {
        if limit == 0 || limit < self.images.len() {
            return Err(Error::new(format!(
                "native image limit must be positive and at least the pinned count {}; requested {limit}",
                self.images.len()
            )));
        }
        self.limit = limit;
        Ok(())
    }

    fn check_capacity(&self) -> Result<()> {
        if self.images.len() >= self.limit {
            return Err(Error::new(format!(
                "native code image limit reached ({}/{}); running plugins were preserved",
                self.images.len(),
                self.limit
            )));
        }
        Ok(())
    }

    fn pin(&mut self, path: PathBuf, library: T) -> Result<()> {
        if !self.images.iter().any(|(known, _)| known == &path) {
            self.check_capacity()?;
            self.images.push((path, library));
        }
        Ok(())
    }
}
static IMAGES: Mutex<ImageRegistry<Arc<libloading::Library>>> = Mutex::new(ImageRegistry {
    limit: DEFAULT_IMAGE_LIMIT,
    images: Vec::new(),
});

/// Set the pinned-image budget shared by this loaded cordis-loader registry.
/// Defaults to 512. Zero and limits below the pinned count are rejected without
/// changing the budget. This never unloads images or resets their count.
pub fn set_native_image_limit(limit: usize) -> Result<()> {
    IMAGES.lock().unwrap().set_limit(limit)
}

pub(crate) fn image_paths() -> (usize, Vec<PathBuf>) {
    let registry = IMAGES.lock().unwrap();
    (
        registry.limit,
        registry
            .images
            .iter()
            .map(|(path, _)| path.clone())
            .collect(),
    )
}
#[derive(Clone)]
pub(crate) struct NativeImage {
    _library: Arc<libloading::Library>,
    factory: Factory,
}
impl NativeImage {
    pub fn open(path: &Path) -> Result<Self> {
        Self::open_checked(path).map_err(|error| error.at(crate::OperationStage::Open))
    }
    fn open_checked(path: &Path) -> Result<Self> {
        let existing = IMAGES
            .lock()
            .unwrap()
            .images
            .iter()
            .find(|(known, _)| known == path)
            .map(|(_, library)| library.clone());
        let library = if let Some(library) = existing {
            library
        } else {
            IMAGES.lock().unwrap().check_capacity()?;
            // SAFETY: caller only supplies a trusted, locally built module. Like
            // every native plugin, library initialization executes trusted code.
            Arc::new(
                unsafe { libloading::Library::new(path) }
                    .map_err(|error| Error::new(format!("{error:?}")))?,
            )
        };
        // The versioned symbol returns only a fixed repr(C) header. No Rust
        // object crosses the boundary before build and shared-runtime checks.
        let header =
            unsafe { library.get::<unsafe extern "C" fn() -> Header>(b"cordis_plugin_module_v1") }
                .map_err(Error::new)?;
        let header = unsafe { header() };
        if header.version != 1
            || header.bytes as usize != std::mem::size_of::<Header>()
            || header.factory == 0
        {
            return Err(Error::new("unsupported native module header"));
        }
        if header.build != cordis_rs::loader::__CORE_BUILD_ID
            || header.types != crate::__private::type_tag()
        {
            return Err(Error::new(
                "native module uses a different Rust/Core build; rebuild with the host's toolchain and shared contracts",
            ));
        }
        if header.runtime != cordis_rs::loader::__runtime_identity() {
            return Err(Error::new(
                "native module has a separate Cordis runtime; build the host using -C prefer-dynamic",
            ));
        }
        // Pin before any factory can return a Rust object, error or panic payload.
        IMAGES
            .lock()
            .unwrap()
            .pin(path.to_owned(), library.clone())?;
        // SAFETY: trusted generated entry, exact build/type tags, same loaded
        // Core and a pinned image. This is not a stable cross-version Rust ABI.
        let factory = unsafe { std::mem::transmute::<usize, Factory>(header.factory) };
        Ok(Self {
            _library: library,
            factory,
        })
    }
    pub fn prepare(&self, config: &serde_json::Value) -> Result<Prepared> {
        prepare(self.factory, config).map_err(|error| error.at(crate::OperationStage::Prepare))
    }
}

fn prepare(factory: Factory, config: &serde_json::Value) -> Result<Prepared> {
    let text = serde_json::to_string(config).map_err(Error::new)?;
    std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| factory(&text)))
        .map_err(|_| Error::new("plugin preparation panicked"))?
        .map_err(Error::new)
}

#[cfg(test)]
#[path = "../tests/unit/native.rs"]
mod tests;
