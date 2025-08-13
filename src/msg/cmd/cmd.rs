use inventory::{collect, iter};
use serenity::{
    all::{Context, Message},
    async_trait,
};

/// A trait for a command that is called via chat message.
#[async_trait]
pub trait Cmd: Send + Sync {
    /// Returns the command's name in calling form (for example, a command
    /// named `Foo` would return something like `"!foo "`).
    fn name(&self) -> &'static str;

    /// Runs the command on the given message.
    async fn run(&self, ctx: &Context, msg: &Message);
}

/// Finds the command (if any) the message calls and runs it.
pub async fn run_cmds(ctx: &Context, msg: &Message) {
    for cmd in iter::<&'static dyn Cmd> {
        if msg.content.starts_with(cmd.name()) {
            cmd.run(ctx, msg).await;
        }
    }
}

// Create a global array of all commands.
collect!(&'static dyn Cmd);

/// Creates a command with the given name and function.
#[macro_export]
macro_rules! new_chat_cmd {
    ($t:ident, $name:expr, $f:expr) => {
        struct $t;

        #[async_trait]
        impl Cmd for $t {
            fn name(&self) -> &'static str {
                $name
            }

            async fn run(&self, ctx: &Context, msg: &Message) {
                $f(ctx, msg).await;
            }
        }

        inventory::submit! { &$t as &dyn Cmd }
    };
}
