pub mod adapter;

#[derive(Clone, Copy, Debug)]
pub enum ZkMode {
    Disabled,
    Prove,
    Verify,
}

#[derive(Clone, Copy, Debug)]
pub struct ZkContext {
    pub mode: ZkMode,
}
