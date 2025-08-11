use std::sync::{atomic::{AtomicBool, Ordering}, Arc};

use async_trait::async_trait;
use pumpkin_util::math::position::BlockPos;
use tokio::sync::Mutex;

use super::BlockEntity;

pub struct CommandBlockEntity {
    pub position: BlockPos,
    pub powered: AtomicBool,
    _condition_met: AtomicBool,
    _auto: AtomicBool,
    pub dirty: AtomicBool,
    pub command: Mutex<Arc<String>>,
}

impl CommandBlockEntity {
    pub const ID: &'static str = "minecraft:command_block";
    pub fn new(position: BlockPos) -> Self {
        Self {
            position,
            powered: AtomicBool::new(false),
            _condition_met: AtomicBool::new(false),
            _auto: AtomicBool::new(false),
            dirty: AtomicBool::new(false),
            command: Mutex::new(Arc::new(String::new())),
        }
    }
    pub async fn set_command(&self, command: String) {
        let mut cmd = self.command.lock().await;
        *cmd = Arc::new(command);
        self.dirty.store(true, Ordering::Relaxed);
    }
    pub async fn get_command(&self) -> Arc<String> {
        self.command.lock().await.clone()
    }
}

#[async_trait]
impl BlockEntity for CommandBlockEntity {
    fn resource_location(&self) -> &'static str {
        Self::ID
    }
    fn get_position(&self) -> BlockPos {
        self.position
    }

    fn from_nbt(_nbt: &pumpkin_nbt::compound::NbtCompound, position: BlockPos) -> Self
    where
        Self: Sized,
    {
        Self::new(position)
    }

    async fn write_nbt(&self, _nbt: &mut pumpkin_nbt::compound::NbtCompound) {}

    fn is_dirty(&self) -> bool {
        self.dirty.load(Ordering::Relaxed)
    }

    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}
