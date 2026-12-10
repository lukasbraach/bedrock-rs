use crate::ProtoVersion;
use crate::version::v898::packets::PackEntry;
use bedrock_macros::{ProtoCodec, packet};

#[packet(id = 7)]
#[derive(ProtoCodec, Clone, Debug)]
pub struct ResourcePackStackPacket<V: ProtoVersion> {
    pub texture_pack_required: bool,
    pub addon_list: Vec<PackEntry>,
    pub base_game_version: V::BaseGameVersion,
    pub experiments: V::Experiments,
    /// Was `include_editor_packs: bool` until 2225; a `u8` of the same width since 2259.
    pub editor_pack_types: u8,
}
