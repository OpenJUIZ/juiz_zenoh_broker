//! zenoh ブローカー経由で別の System の Process / Container を操作するテスト
//!
//! 中身はブローカー共通のスイート (juiz_broker_suite::remote、juiz#522)。qmp と同じ確かめ (docs/spec/zenoh-broker.md §10)。
//! - 同じプロセス内: System 自身の zenoh ブローカーに zenoh の BrokerProxy で繋ぎ、
//!   Zenoh のクライアント → Zenoh のサーバー → CRUDBroker → CoreBroker の経路を通す。
//! - 別プロセス: juiz コマンドに zenoh のプラグインを読ませてサーバーを起動し、
//!   テスト側の System から zenoh の BrokerProxy で Operation を呼ぶ。
//!   プラグインは `cargo test -p juiz_zenoh_broker` が juiz_core の feature なしで作るので、
//!   既定の feature の juiz に feature なしのプラグインを読ませる確かめ (juiz#450) も兼ねる。
//! - 画像・数の配列・Topic の push を生バイトのフレームで送る (juiz#234)。
//!
//! プラグイン (juiz_zenoh_broker, increment_process, example_container, timer_ec) と juiz コマンドは
//! JUIZ_BROKER_SUITE_TARGET_DIR にビルドされている前提 (scripts/test.sh、CI も同じ)。

use crate::common::*;
use juiz_core::env_logger;
use juiz_core::prelude::*;

#[test]
fn broker_api_in_same_process() -> JuizResult<()> {
    let _ = env_logger::try_init();
    remote::broker_api_in_same_process(&ZENOH)
}

#[test]
fn broker_api_between_processes() -> JuizResult<()> {
    let _ = env_logger::try_init();
    remote::broker_api_between_processes(&ZENOH)
}

#[test]
fn sends_images_and_arrays_as_frames() -> JuizResult<()> {
    let _ = env_logger::try_init();
    remote::sends_images_and_arrays(&ZENOH)
}

/// トレースの文脈がフレームの trace で届く (juiz の docs/spec/telemetry.md §7.3、juiz#714)。
/// プラグインはフレームの中を見ずに運ぶだけなので、プラグインは変えていない
#[test]
fn trace_context_is_carried_in_frames() -> JuizResult<()> {
    let _ = env_logger::try_init();
    remote::trace_propagates(&ZENOH)
}
