//! 界面层总入口：导出设计参数、组件与编号注册表。
//! UI module root: exports design language, widgets and the id registry.

pub mod design;
pub mod id;
pub mod widgets;

pub use design::DesignLanguages;
pub use id::{DMIId, DMIRecord, DMIWidgetKind, list_id};
pub use widgets::{
    DMIButton, DMIButtonKind, DMICheckbox, DMILabel, DMIRadio, DMISelect, DMISlider, DMITextInput,
    DMIUpdate,
};
