use crate::ProtoVersion;
use bedrock_macros::{ProtoCodec, packet};

#[packet(id = 85)]
#[derive(ProtoCodec, Clone, Debug)]
pub struct TransferPlayerPacket<V: ProtoVersion> {
    pub server_address: String,
    #[endianness(le)]
    pub server_port: u16,
    pub reload_world: bool,
    pub gatherings_config: Option<V::GatheringsConfig>,
    /// New in 2259. A client reading a 2259 transfer without this byte discards the packet,
    /// the same way a missing `reload_world` once did.
    pub ui_options: Option<TransferPlayerUiOptions>,
}

#[derive(ProtoCodec, Clone, Debug)]
pub struct TransferPlayerUiOptions {
    pub title_text: Option<String>,
    pub body_text: Option<String>,
    pub title_visible: Option<bool>,
    pub body_visible: Option<bool>,
    pub cancel_button_text: Option<String>,
    pub cancel_button_visible: Option<bool>,
    #[endianness(le)]
    pub cancel_button_delay_seconds: Option<f32>,
}
