use frogmyr::Rel;

#[derive(Debug, Clone, Copy)]
pub struct BlockDatalog;

impl BlockDatalog {
    pub(crate) const BLOCK_CANDIDATE: Rel = Rel("block_candidate");
}
