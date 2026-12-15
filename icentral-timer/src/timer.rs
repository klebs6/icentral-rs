// ---------------- [ File: icentral-timer/src/timer.rs ]
crate::ix!();

pub struct Timer {
    start: Instant,
    stop:  Option<Instant>,
}

impl Default for Timer {

    fn default() -> Self {

        debug!("creating timer");

        Self {
            start: Instant::now(),
            stop:  None,
        }
    }
}

impl Timer {

    pub fn start(&mut self)  {
        
        debug!("starting timer");

        self.start = Instant::now();
        self.stop = None;
    }
    
    pub fn stop(&mut self)  {

        debug!("stopping timer");
        
        self.stop = Some(Instant::now());
    }
    
    pub fn interval(&mut self) -> Duration {

        let interval = *self.stop.get_or_insert_with(Instant::now) - self.start;

        debug!("computed timer interval: {:?}", interval);

        interval
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn interval_freezes_the_current_run_and_restart_clears_it() {
        let mut timer = Timer::default();
        assert!(timer.stop.is_none());
        let first_run = timer.interval();
        assert!(timer.stop.is_some());
        assert_eq!(timer.interval(), first_run);

        timer.start();
        assert!(timer.stop.is_none());
        timer.stop();
        let second_run = timer.interval();
        assert_eq!(timer.interval(), second_run);
    }
}
