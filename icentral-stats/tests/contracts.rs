use icentral_stats::{SimpleStats, SpeedupStats};
use std::time::Duration;

#[test]
fn duration_deviations_below_and_above_the_mean_are_squared() {
    let mut values = vec![
        Duration::from_secs(5),
        Duration::from_secs(1),
        Duration::from_secs(3),
    ];
    let result = SimpleStats::from(&mut values);
    assert_eq!(result.mean, Duration::from_secs(3));
    assert_eq!(result.median, Duration::from_secs(3));
    assert_eq!(result.min, Duration::from_secs(1));
    assert_eq!(result.max, Duration::from_secs(5));
    assert_eq!(
        result.stddev,
        Duration::from_secs_f64((8.0_f64 / 3.0).sqrt())
    );
}

#[test]
fn speedup_statistics_keep_fractional_deviations() {
    let mut values = vec![2.5, 0.5, 1.5];
    let result = SpeedupStats::from(&mut values);
    assert_eq!(result.mean, 1.5);
    assert_eq!(result.median, 1.5);
    assert_eq!(result.min, 0.5);
    assert_eq!(result.max, 2.5);
    assert!((result.stddev - (2.0_f64 / 3.0).sqrt()).abs() < 1e-12);
}
