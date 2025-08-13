use inventory::{collect, iter};
use serenity::{
    all::{Context, Message},
    async_trait,
};

/// A trait for a prodecure that is called on every message.
#[async_trait]
pub trait Proc: Send + Sync {
    /// Runs the procedure on the given message.
    async fn run(&self, ctx: &Context, msg: &Message);
}

/// Runs the message procedures on the given message.
pub async fn run_procs(ctx: &Context, msg: &Message) {
    for proc in iter::<&'static dyn Proc> {
        proc.run(ctx, msg).await;
    }
}

// Create a global array of all procedures.
collect!(&'static dyn Proc);

#[macro_export]
macro_rules! new_chat_proc {
    ($t:ident, $f:expr) => {
        struct $t;

        #[async_trait]
        impl Proc for $t {
            async fn run(&self, ctx: &Context, msg: &Message) {
                $f(ctx, msg).await;
            }
        }

        inventory::submit! { &$t as &dyn Proc }
    };
}
