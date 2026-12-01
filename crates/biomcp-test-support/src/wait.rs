//! Wall-clock budgets for machine waits in the test harness.
use std::time::Duration;

const WAIT_MULTIPLIER: &str = "BIOMCP_TEST_WAIT_MULTIPLIER";
const DEFAULT_WAIT_MULTIPLIER: f64 = 2.0;

/// Scale a harness wait. Keep deadlines or timings asserted by a test fixed.
#[must_use]
#[expect(
    clippy::panic,
    clippy::expect_used,
    reason = "A malformed wait multiplier must stop the test run rather than fall back silently"
)]
pub fn machine_wait(duration: Duration) -> Duration {
    let multiplier = std::env::var(WAIT_MULTIPLIER).map_or_else(
        |error| match error {
            std::env::VarError::NotPresent => DEFAULT_WAIT_MULTIPLIER,
            std::env::VarError::NotUnicode(_) => panic!("{WAIT_MULTIPLIER} must be UTF-8"),
        },
        |value| {
            value
                .parse::<f64>()
                .expect("test wait multiplier must be numeric")
        },
    );
    assert!(
        multiplier.is_finite() && multiplier >= 1.0,
        "{WAIT_MULTIPLIER} must be finite and at least 1"
    );
    duration.mul_f64(multiplier)
}
