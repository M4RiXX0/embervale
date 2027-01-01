//! Run the same simulation without a renderer or a local character.
use super::*;
use bevy::tasks::{IoTaskPool, TaskPoolBuilder};
use std::{
    io::BufRead,
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    },
    thread,
};

const STEP: Duration = Duration::from_nanos(1_000_000_000 / 30);

#[derive(Default)]
struct Console {
    stop: AtomicBool,
    save: AtomicBool,
}

fn console() -> io::Result<Arc<Console>> {
    let console = Arc::new(Console::default());
    let signal = console.clone();
    bevy::app::ctrlc::set_handler(move || signal.stop.store(true, Ordering::Relaxed))
        .map_err(io::Error::other)?;
    let input = console.clone();
    thread::Builder::new()
        .name("console".into())
        .spawn(move || {
            // EOF is normal for services running without a terminal.
            for line in io::stdin().lock().lines().map_while(Result::ok) {
                match line.trim() {
                    "save" => input.save.store(true, Ordering::Relaxed),
                    "stop" => input.stop.store(true, Ordering::Relaxed),
                    _ => {}
                }
            }
        })?;
    Ok(console)
}

pub fn run(arg: Option<String>) -> io::Result<()> {
    let locale = Locale::load();
    let error = |key| io::Error::other(locale.text(key).to_owned());
    let arg = arg.ok_or_else(|| error("server.usage"))?;
    let entry = crate::library::scan(&crate::library::root())?
        .into_iter()
        .find(|e| {
            !e.trash
                && arg
                    .parse()
                    .map_or_else(|_| e.title == arg, |id: usize| e.id == id)
        })
        .ok_or_else(|| error("server.missing"))?;
    entry.check()?;
    let mut time = Time::default();
    time.advance_by(STEP);
    let mut frame = Frame {
        session: &mut Session {
            file: entry.file,
            title: entry.title,
            slot: entry.id,
            unattended: true,
            ..default()
        },
        world: &mut World::default(),
        sun: &mut SolarTime::default(),
        tf: &mut Transform::default(),
        player: &mut Player::default(),
        time: &time,
    };
    let mut server = Server::open(&mut frame, false, default(), &locale)
        .ok_or_else(|| io::Error::other(frame.session.message.render(&locale)))?;
    if !frame.session.shared {
        return Err(error("server.private"));
    }
    server.sharing(frame.session)?;
    let console = console()?;
    IoTaskPool::get_or_init(|| TaskPoolBuilder::new().num_threads(1).build());
    bevy::tasks::ComputeTaskPool::get_or_init(|| {
        let cpus = thread::available_parallelism().map_or(1, usize::from);
        TaskPoolBuilder::new().num_threads(cpus.clamp(1, 4)).build()
    });
    println!(
        "{} · {}",
        locale.world_title(entry.id, &frame.session.title),
        locale.text("server.ready")
    );
    let mut next = Instant::now();
    loop {
        server.tick(&mut frame, default(), &locale, default(), false);
        let stop = console.stop.swap(false, Ordering::Relaxed);
        let save = stop || console.save.swap(false, Ordering::Relaxed);
        let saved = server.checkpoint(&mut frame, save);
        if save {
            println!("{}", frame.session.message.render(&locale));
            if stop && saved {
                return Ok(());
            }
        }
        next += STEP;
        let now = Instant::now();
        if next < now {
            next = now;
        } else {
            thread::sleep(next - now);
        }
    }
}
