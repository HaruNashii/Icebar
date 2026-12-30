// ============ IMPORTS ============
use notify::{EventKind, RecursiveMode, Watcher, recommended_watcher};
use std::{path::PathBuf, pin::Pin};





// ============ CRATES ============
use crate::update::Message;





// ============ FUNCTIONS ============
// The subscription restarts whenever the list of linked files changes
pub fn config_file_watcher(reload_interval: u64, cli_config: Option<String>, linked_files: Vec<PathBuf>) -> iced::Subscription<Message> { iced::Subscription::run_with((reload_interval, cli_config, linked_files), config_watcher_stream) }



fn config_watcher_stream(data: &(u64, Option<String>, Vec<PathBuf>)) -> Pin<Box<dyn futures::Stream<Item = Message> + Send>>
{
    let reload_interval = data.0;
    let cli_config = data.1.clone();
    let linked_files = data.2.clone();
    Box::pin(async_stream::stream!
    {
        let config_path = if let Some(user_config_path) = cli_config
        {
            let path_string = if user_config_path.ends_with(".ron")
            {
                user_config_path
            }
            else
            {
                if user_config_path.ends_with("/")
                {
                    format!("{user_config_path}config.ron")
                }
                else
                {
                    format!("{user_config_path}/config.ron")
                }
            };
            let mut path = PathBuf::new();
            path.push(path_string);
            path
        }
        else
        {
            home::home_dir().unwrap_or_default().join(".config/icebar/config.ron")
        };
        let mut watched_files = linked_files;
        watched_files.push(config_path);
        let mut watch_dirs: Vec<PathBuf> = watched_files.iter().map(|f| f.parent().map(|p| p.to_path_buf()).unwrap_or_else(|| f.clone())).collect();
        watch_dirs.sort();
        watch_dirs.dedup();
        let (tx, mut rx) = tokio::sync::mpsc::unbounded_channel();

        let (shutdown_tx, shutdown_rx) = std::sync::mpsc::channel::<()>();

        std::thread::spawn(move ||
        {
            let tx_inner = tx.clone();
            let mut watcher = match recommended_watcher(move |res: notify::Result<notify::Event>|
            {
                if let Ok(event) = res
                {
                    let affects_config = event.paths.iter().any(|p| watched_files.contains(p));
                    if !affects_config { return; }

                    match event.kind
                    {
                        EventKind::Modify(_) | EventKind::Create(_) | EventKind::Remove(_) => { let _ = tx_inner.send(()); }
                        _ => {}
                    }
                }
            })
            {
                Ok(w)  => w,
                Err(_) => return
            };

            // A linked file may point to a missing directory, so keep any watch that works
            let watching = watch_dirs.iter().filter(|dir| watcher.watch(dir, RecursiveMode::NonRecursive).is_ok()).count();
            if watching == 0
            {
                return;
            }

            let _ = shutdown_rx.recv();
        });

        let _shutdown_guard = shutdown_tx;

        while rx.recv().await.is_some()
        {
            tokio::time::sleep(std::time::Duration::from_millis(reload_interval)).await;
            while rx.try_recv().is_ok() {}
            yield Message::ConfigChanged;
        }
    })
}
