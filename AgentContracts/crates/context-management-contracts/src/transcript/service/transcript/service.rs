//! transcript 的Cordis 服务句柄。

use crate::transcript::TranscriptApi;
use cordis_rs::Service;

pub struct TranscriptService {
    pub api: Box<dyn TranscriptApi>,
}

impl Service for TranscriptService {
    const NAME: &'static str = "codeagent.transcript";
}
