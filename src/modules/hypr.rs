// ============ IMPORTS ============
use std::pin::Pin;
use hyprland::{data::{Workspace, Workspaces}, dispatch::*, event_listener::EventListener, prelude::*};





// ============ CRATES ============
use crate::{modules::workspaces::UserWorkspaceAction, update::Message};





// ============ FUNCTIONS ============
pub fn hypr_event_subscription() -> Pin<Box<dyn futures::Stream<Item = Message> + Send>>
{
    Box::pin(async_stream::stream!
    {
        yield Message::UpdateHyprWorkspaces;
        yield Message::UpdateFocusedWindowHypr;
        loop
        {
            let (tx, mut rx) = tokio::sync::mpsc::unbounded_channel::<Message>();

            let tx_ws  = tx.clone();
            let tx_win = tx.clone();

            let (shutdown_tx, shutdown_rx) = std::sync::mpsc::channel::<()>();

            std::thread::spawn(move ||
            {
                let mut listener = EventListener::new();

                let t = tx_ws.clone();
                listener.add_workspace_changed_handler(move |_| { let _ = t.send(Message::UpdateHyprWorkspaces); });

                let t = tx_ws.clone();
                listener.add_workspace_added_handler(move |_| { let _ = t.send(Message::UpdateHyprWorkspaces); });

                let t = tx_ws.clone();
                listener.add_workspace_deleted_handler(move |_| { let _ = t.send(Message::UpdateHyprWorkspaces); });

                let t = tx_ws.clone();
                listener.add_workspace_moved_handler(move |_| { let _ = t.send(Message::UpdateHyprWorkspaces); });

                let t = tx_ws.clone();
                listener.add_workspace_renamed_handler(move |_| { let _ = t.send(Message::UpdateHyprWorkspaces); });

                let t = tx_win.clone();
                listener.add_active_window_changed_handler(move |_| { let _ = t.send(Message::UpdateFocusedWindowHypr); });

                let t = tx_win.clone();
                listener.add_window_opened_handler(move |_| { let _ = t.send(Message::UpdateFocusedWindowHypr); });

                let t = tx_win.clone();
                listener.add_window_closed_handler(move |_| { let _ = t.send(Message::UpdateFocusedWindowHypr); });

                let t = tx_win.clone();
                listener.add_window_moved_handler(move |_| { let _ = t.send(Message::UpdateFocusedWindowHypr); });

                let t = tx_win.clone();
                listener.add_window_title_changed_handler(move |_| { let _ = t.send(Message::UpdateFocusedWindowHypr); });

                if let Err(e) = listener.start_listener()
                {
                    eprintln!("[icebar] hypr event listener error: {e}");
                }

                let _ = shutdown_rx.try_recv();
            });

            let _shutdown_guard = shutdown_tx;

            drop(tx);
            while let Some(msg) = rx.recv().await
            {
                yield msg;
            }

            eprintln!("[icebar] hypr event listener stopped — reconnecting in 2s");
            tokio::time::sleep(std::time::Duration::from_secs(2)).await;
        }
    })
}



pub fn workspace_count() -> Vec<i32>
{
    let result_workspaces = Workspaces::get();
    if let Ok(all_workspaces) = result_workspaces
    {
        all_workspaces.iter().map(|item| item.id).collect()
    }
    else
    {
        Vec::new()
    }
}



pub fn current_workspace() -> i32
{
    let result = Workspace::get_active();
    if let Ok(value) = result
    {
        value.id
    }
    else
    {
        0
    }
}



pub fn change_workspace_hypr(action: UserWorkspaceAction)
{
    let (target, legacy) = match action
    {
        UserWorkspaceAction::ChangeWithIndex(id) => (id.to_string(), WorkspaceIdentifierWithSpecial::Id(id)),
        UserWorkspaceAction::MoveNext            => ("+1".to_string(), WorkspaceIdentifierWithSpecial::Relative(1)),
        UserWorkspaceAction::MovePrev            => ("-1".to_string(), WorkspaceIdentifierWithSpecial::Relative(-1))
    };

    // Hyprland 0.55+ with a Lua config only accepts Lua dispatchers
    let lua_args = format!("workspace = \"{target}\" }})");
    let Err(lua_err) = Dispatch::call(DispatchType::Custom("hl.dsp.focus({", &lua_args)) else { return };

    // Older versions and hyprlang configs still use the legacy syntax
    if let Err(legacy_err) = Dispatch::call(DispatchType::Workspace(legacy))
    {
        eprintln!("[icebar] couldn't switch workspace\n  lua: {lua_err}\n  legacy: {legacy_err}");
    }
}
