use super::*;
use crate::localization::text;
use std::time::{Duration, Instant};

impl<H: Host> Vm<'_, H> {
    pub fn run(&mut self, options: RunOptions) -> Result<RunResult> {
        let mut progress = RunResult {
            steps: 0,
            stopped: false,
            close: false,
        };
        if self.script.code.is_empty() {
            return Ok(progress);
        }
        let mut last = None;
        if !self.wait_until(
            Instant::now() + Duration::from_millis(u64::from(options.delay)),
            last,
        ) {
            progress.stopped = true;
            return Ok(progress);
        }
        let mut passes = 0u64;
        let mut ready = Instant::now();
        'run: while !self.halted {
            if !self.wait_until(ready, last) {
                progress.stopped = true;
                break;
            }
            for i in 0..self.fibers.len() {
                self.current = i;
                for _ in 0..256 {
                    let fiber = &self.fibers[i];
                    if !fiber.active || fiber.wake > ready {
                        break;
                    }
                    if self.halted {
                        break 'run;
                    }
                    if self.control.state.load(Ordering::Acquire) == 1
                        && !self.wait_until(ready, last)
                        || self.control.stopped()
                    {
                        progress.stopped = true;
                        break 'run;
                    }
                    let pc = self.fibers[i].pc;
                    let Some(ins) = self.script.code.get(pc) else {
                        if i != 0 || pc != self.script.code.len() {
                            return Err(text::SCRIPT_BOUNDS.get().into());
                        }
                        passes += 1;
                        if options.repeats != 0 && passes >= u64::from(options.repeats) {
                            break 'run;
                        }
                        self.fibers[i].pc = 0;
                        if options.interval > 0 {
                            self.fibers[i].wake =
                                Instant::now() + Duration::from_millis(u64::from(options.interval));
                            break;
                        }
                        continue;
                    };
                    self.fibers[i].pc += 1;
                    progress.steps += 1;
                    if options.max_steps > 0 && progress.steps > options.max_steps {
                        return Err(text::INSTRUCTION_LIMIT.get().into());
                    }
                    let stepping = self.control.state.load(Ordering::Acquire) == 3;
                    last = Some((i, pc));
                    if let Err(e) = self.execute(&ins.op) {
                        if self.control.stopped() {
                            progress.stopped = true;
                            break 'run;
                        }
                        return Err(format!(
                            "{}({}): {e}",
                            self.script.files[ins.file].display(),
                            ins.line
                        ));
                    }
                    if stepping
                        && self
                            .control
                            .state
                            .compare_exchange(3, 1, Ordering::AcqRel, Ordering::Acquire)
                            .is_ok()
                        && !self.halted
                        && !self.wait_until(Instant::now(), last)
                    {
                        progress.stopped = true;
                        break 'run;
                    }
                }
            }
            ready = Instant::now();
            if let Some(next) = self
                .fibers
                .iter()
                .filter(|f| f.active)
                .map(|f| f.wake)
                .min()
                && next > ready
            {
                if !self.wait_until(next, last) {
                    progress.stopped = true;
                    break;
                }
                ready = Instant::now();
            }
        }
        progress.close = self.close;
        Ok(progress)
    }
}
