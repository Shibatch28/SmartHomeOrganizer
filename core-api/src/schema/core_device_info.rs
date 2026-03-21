//! # Core-API デバイス情報 定義モジュール
//!
//! このモジュールは， Core-API が外部に対して公開する
//! デバイスのデータ構造を定義する．

use serde::{Serialize, Deserialize};
use specta::prelude::*;

/// デバイスのカテゴリー分類
#[derive(Serialize, Deserialize, Type, Debug, Clone, Copy, PartialEq, Eq)]
pub enum CoreDeviceType {
    /// ネットワークハブ
    Hub,
    /// 照明器具
    CeilingLight,
    /// センサー類
    Sensor,
    /// その他
    Unknown,
}

/// 全てのデバイスに共通する基本情報
#[derive(Serialize, Deserialize, Type, Debug, Clone)]
pub struct CoreDeviceInfo {
    /// デバイスを一意に特定するための ID
    pub id: String,
    /// ユーザがデバイスに対して設定した表示名
    pub name: String,
    /// デバイスの種類
    pub deviceType: CoreDeviceType,
}
