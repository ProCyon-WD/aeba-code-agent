//! session 的Cordis 服务句柄。

use crate::session::SessionApi;
use cordis_rs::Service;

pub struct SessionService {
    pub api: Box<dyn SessionApi>,
}

impl Service for SessionService {
    const NAME: &'static str = "codeagent.context.session";
}
