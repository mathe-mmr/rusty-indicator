use std::{fs::File, sync::Mutex};
use std::{
    option::{
        self,
        Option::{None, Some},
    },
    sync::{Arc, RwLock},
    thread,
    time::Duration,
};
use tokio::{
    sync::{
        Notify,
        watch::{self, Receiver, Sender},
    },
    task,
    time::{self, MissedTickBehavior},
};
use tracing::{debug, info, instrument, warn};
use tracing_subscriber::{filter::EnvFilter, fmt, layer::SubscriberExt, util::SubscriberInitExt};

use crate::systeminfo::cpu;

#[cfg(test)]
use rstest_reuse;

mod lminfo;
mod systeminfo;
pub mod utils;

pub mod ui;

#[tokio::main]
#[instrument(level = "warn", name = "main")]
async fn main() {
    let log_file = File::create("rusty-indicator.log").expect("could not create log file");

    tracing_subscriber::registry()
        .with(
            fmt::layer()
                .with_writer(Mutex::new(log_file))
                .with_ansi(false), // no color codes in the file
        )
        .with(EnvFilter::from_default_env())
        .init();
    if cfg!(not(target_os = "linux")) {
        warn!("This system is not officially supported! It may not work");
    }

    let syst_info = systeminfo::SystemInfo::new();

    let cpu_tx: Option<Sender<ui::cpu::CpuView>>;
    let cpu_rx: Option<Receiver<ui::cpu::CpuView>>;

    let (cpu_tx, cpu_rx) = match syst_info.cpu() {
        Some(c) => {
            let (t, r) = watch::channel(ui::cpu::CpuView::new_from_cpu_struct(c));
            (Some(t), Some(r))
        }
        None => (None, None),
    };

    let syst_info = Arc::new(RwLock::new(syst_info));
    let lm_info = Arc::new(tokio::sync::RwLock::new(lminfo::LmInfo::new().await));

    /* Welp, this is complicated, but here I go try explaining it
    I'm gonna be honest, AI suggested me I use Arc, oh well!
    But basically, syst_info has as lot of people wanting to read it! A lot!, and by people I mean threads!
    Now what happens if you got one thing shared with a lot of people? That's right, Rust throws out an error, basically you can't simply
    have one thing with a lot of owners
    So we make an Arc
    An Arc is basically, an pointer.
    "Hah? Wdym pointer?" Basically, it points to the struct (the memory to be exact), so it's like an desktop shortcut!
    So, instead of distributing the same struct to everybody or handing out everybody a clone, which, respectfully, makes a huge mess, or fills the memory
    You distribute this thing. And the special part is that it keeps track of those who are accessing it, specifically, those who cloned it.
    The RwLock, which I explain later, also adds some more safety */
    let syst_info_updated_notify = Arc::new(Notify::new());
    /* This part is simple, imagine there's a massive bell
    And that the tasks who read syst_info, are all asleep
    When syst_info updates, it's like ringing this bell! Everybody wakes up and updates their stuff!
    */

    let sys_writer_info = Arc::clone(&syst_info); // * This is just the syst_info clone belonging to the writer task.
    let sys_writer_notify = Arc::clone(&syst_info_updated_notify);

    thread::spawn(move || {
        // * This move is funny, you know how rust works based on keys and owners?
        // * Well, when you use this funny thing called move, everything inside this gets moved (and owned) by the task!
        loop {
            {
                let mut info = match sys_writer_info.write() {
                    Ok(guard) => guard,
                    Err(poisoned) => {
                        warn!("RwLock has been poisoned, recovering safely.");
                        poisoned.into_inner()
                    }
                }; // * This is something that will never happen (as of Dec 18), but you can never be too safe
                // * If another thread that was writing to syst_info panicked, it would poison the thing, and rwlock would be stuck
                // * This recovers safely.

                /* The RwLock is the special part.
                What RwLock does, is basically control who is touching the data, it allows many to read it, but only one to write it at a time
                Oh yeah, the match part is to add recovering
                */
                info.update();

                if let Some(cpu) = info.cpu() {
                    info!("---------------------");
                    for (i, core) in cpu.cores.iter().enumerate() {
                        info! {"Core {}@{}°C", i, core.temp_string()
                        }
                    }
                    if let Some(tx) = &cpu_tx {
                        tx.send_replace(ui::cpu::CpuView::new_from_cpu_struct(cpu));
                    }
                }

            }
            sys_writer_notify.notify_waiters();
            thread::sleep(Duration::from_millis(500));
        }
    });

    let lm_info_writer = Arc::clone(&lm_info);
    let lm_info_notify = Arc::new(Notify::new());

    // Readings for the UI. Only the latest value is kept.
    let (fan_tx, fan_rx) = watch::channel(Vec::new());

    tokio::spawn(async move {
        let mut interval = time::interval(Duration::from_millis(500));
        interval.set_missed_tick_behavior(MissedTickBehavior::Skip);
        loop {
            interval.tick().await;
            {
                let mut lm_info = lm_info_writer.write().await;

                if let Some(lm_info_inner) = lm_info.as_mut() {
                    lm_info_inner.update_fans().await;
                    for fan in lm_info_inner.fans() {
                        debug!("{}@{} - {}RPM", fan.label(), fan.chip(), fan.speed());
                    }

                    let readings = lm_info_inner
                        .fans()
                        .into_iter()
                        .map(|fan| ui::FanReading {
                            chip: fan.chip().to_string(),
                            label: fan.label().to_string(),
                            rpm: fan.speed() as f64,
                        })
                        .collect();
                    fan_tx.send_replace(readings);
                }

                lm_info_notify.notify_waiters();
            }
        }
    });

    let handle = task::spawn_blocking(move || -> std::io::Result<()> {
        let mut terminal = ratatui::init();

        match terminal.clear() {
            Ok(()) => (),
            Err(e) => {
                warn!("Error clearing terminal: {}", e);
                print!("{}", "\n".repeat(100));
                thread::sleep(Duration::from_millis(2000));
            }
        };

        let mut ui = ui::Ui::new(fan_rx, cpu_rx, terminal);

        let result = ui.run();

        ratatui::restore();
        result
    });

    match handle.await {
        Ok(Ok(())) => {}
        Ok(Err(e)) => eprintln!("UI error: {e}"),
        Err(e) => eprintln!("UI task failed: {e}"),
    }
}
