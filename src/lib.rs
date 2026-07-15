pub mod error;
pub mod portfolio;
pub mod position;
pub mod tui;

// Library facade so integration tests can `use portfolio_rs::...`.
// The binary (main.rs) has its own real implementations; these stubs only exist
// so the library target compiles (tui.rs references these crate-root functions).
pub async fn create_live_portfolio(
    _: String,
) -> (portfolio::Portfolio, tui::NetworkStatus) {
    (portfolio::Portfolio::new(), tui::NetworkStatus::Disconnected)
}

pub async fn create_live_portfolio_with_logging(
    _: String,
    _: bool,
) -> (portfolio::Portfolio, tui::NetworkStatus) {
    (portfolio::Portfolio::new(), tui::NetworkStatus::Disconnected)
}
