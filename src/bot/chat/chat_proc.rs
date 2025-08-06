use serenity::{
    all::{Context, Message},
    async_trait,
};

use super::{Glaze, Pasta};

/// A chat command that is run for every message sent.
#[async_trait]
pub trait ChatProc: Send + Sync {
    /// Runs the procedure.
    async fn run(&self, ctx: &Context, msg: &Message);
}

pub struct ChatProcs;

impl ChatProcs {
    /// Runs the chat procedures.
    pub async fn run(ctx: &Context, msg: &Message) {
        for proc in Self::PROCS {
            proc.run(ctx, msg).await;
        }
    }

    /// A collection of all chat procedures.
    const PROCS: [&dyn ChatProc; 2] = [&Glaze, &Pasta];
}

/// Creates a chat procedure with the given name, `should_run`, and `run` functions.
#[macro_export]
macro_rules! chat_proc {
    ($t:ident, $run:expr) => {
        pub struct $t;

        #[async_trait]
        impl ChatProc for $t {
            async fn run(&self, ctx: &Context, msg: &Message) {
                $run(ctx, msg).await
            }
        }
    };
}
