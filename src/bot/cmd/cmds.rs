use serenity::{
    all::{Context, Message},
    async_trait,
};

use super::{Btd, Conch};

/// A chat command for the Trol bot.
#[async_trait]
pub trait Cmd: Send + Sync {
    /// Returns the command's name in command form.
    fn name(&self) -> &str;

    /// Responds to the message.
    async fn respond(&self, ctx: &Context, msg: &Message);
}

pub struct Cmds;

impl Cmds {
    /// Runs any command(s) that the message is calling.
    pub async fn run(ctx: &Context, msg: &Message) {
        for cmd in Self::CMDS {
            if msg.content.starts_with(cmd.name()) {
                cmd.respond(ctx, msg).await;
            }
        }
    }

    /// A list of all commands.
    const CMDS: [&dyn Cmd; 2] = [&Conch, &Btd];
}

/// Returns a command after formatting its name.
#[macro_export]
macro_rules! new_cmd {
    ($t:ident, $name:literal, $respond:expr) => {
        pub struct $t;

        #[async_trait]
        impl Cmd for $t {
            fn name(&self) -> &str {
                concat!("!", $name, " ")
            }

            async fn respond(&self, ctx: &Context, msg: &Message) {
                $respond(ctx, msg).await
            }
        }
    };
}
