use std::sync::Mutex;

use icentral_errors::{BetweennessCentralityError as Error, ParallelICentralError};

#[test]
fn preserves_keys_and_numeric_error_sources() {
    assert!(matches!(Error::no_key(13), Error::NoKey { key: 13 }));
    let parse: Error = "invalid".parse::<usize>().unwrap_err().into();
    assert!(matches!(parse, Error::ParseIntError(_)));

    let failed_conversion = u8::try_from(256u16).unwrap_err();
    let parallel: ParallelICentralError = failed_conversion.into();
    assert!(matches!(
        parallel,
        ParallelICentralError::TryFromIntError(_)
    ));
}

#[test]
fn reports_the_value_under_a_poisoned_lock() {
    let lock = Mutex::new(26);
    let poison = std::panic::catch_unwind(|| {
        let _guard = lock.lock().unwrap();
        panic!("poison the test lock");
    });
    assert!(poison.is_err());
    let error: Error = lock.lock().unwrap_err().into();
    assert!(matches!(error, Error::Poisoned { msg } if msg.contains("26")));
}
