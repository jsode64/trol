pub mod cmd;
pub mod proc;

use serenity::all::{Context, Message};

/// Runs the procedures on the given message and any command it calls.
pub async fn process_msg(ctx: &Context, msg: &Message) {
    use cmd::run_cmds;
    use proc::run_procs;

    run_cmds(ctx, msg).await;
    run_procs(ctx, msg).await;
}
