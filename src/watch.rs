use std::path::Path;

use notify::{Event, RecommendedWatcher, RecursiveMode, Watcher};
use tokio::{runtime, sync::mpsc};

pub async fn watch_dir<P: AsRef<Path>>(
    path: P,
    tx: mpsc::Sender<notify::Result<Event>>,
) -> notify::Result<()> {
    let config = notify::Config::default().with_poll_interval(std::time::Duration::from_secs(5));

    let handle = runtime::Handle::current();

    let mut watcher = RecommendedWatcher::new(
        move |res| {
            let tx = tx.clone();
            handle.spawn(async move {
                if let Err(e) = tx.send(res).await {
                    log::error!("Failed to send watch event: {:?}", e);
                }
            });
        },
        config,
    )?;

    watcher.watch(path.as_ref(), RecursiveMode::NonRecursive)?;

    tokio::signal::ctrl_c()
        .await
        .expect("Failed to listen for Ctrl+C");

    Ok(())
}
