//! Storage driver binding stub.

use crate::r#impl::{HaceIoDriver, IoOpError, IoOpResult};
use crate::{IoBufferId, IoChannel, IoCursor, IoHandle, IoMode, IoPermission, IoScope};

pub struct StorageDriver;

impl HaceIoDriver for StorageDriver {
    fn open(
        &self,
        _scope: IoScope,
        _channel: IoChannel,
        _mode: IoMode,
        _permission: IoPermission,
    ) -> Result<IoHandle, IoOpError> {
        Err(IoOpError::Unsupported)
    }

    fn read(
        &self,
        _handle: IoHandle,
        _buffer: IoBufferId,
        _cursor: IoCursor,
        _len: u32,
    ) -> Result<IoOpResult, IoOpError> {
        Err(IoOpError::Unsupported)
    }

    fn write(
        &self,
        _handle: IoHandle,
        _buffer: IoBufferId,
        _cursor: IoCursor,
        _len: u32,
    ) -> Result<IoOpResult, IoOpError> {
        Err(IoOpError::Unsupported)
    }

    fn flush(&self, _handle: IoHandle) -> Result<IoOpResult, IoOpError> {
        Err(IoOpError::Unsupported)
    }

    fn close(&self, _handle: IoHandle) -> Result<IoOpResult, IoOpError> {
        Err(IoOpError::Unsupported)
    }
}
