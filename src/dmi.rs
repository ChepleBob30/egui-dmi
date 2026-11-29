//! DMI 层总入口：声明各子模块，并导出对外的接口。
//! DMI entry file: declares submodules and exports the public interface.

pub mod access;
pub mod call;
pub mod console;
pub mod interface;
pub mod observe;
pub mod state;
pub mod widgets;

pub use access::DMIAction;
pub use call::{call_dmi, DMICommand, DMIComplexity, DMIFailure, DMIRequestType};
pub use console::DMIConsole;
pub use observe::{DMIBasics, DMIFlags, DMIWidgetSnapshot, snapshot_of};

/// 串行化共享全局数据的测试：会话表、动作队列与各帧绘制断言。
/// Serializes tests that share the session tables and action queue.
#[cfg(test)]
pub(crate) fn session_test_lock() -> &'static std::sync::Mutex<()> {
    static LOCK: std::sync::OnceLock<std::sync::Mutex<()>> = std::sync::OnceLock::new();
    LOCK.get_or_init(|| std::sync::Mutex::new(()))
}
