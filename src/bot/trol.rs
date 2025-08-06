use serenity::{
    all::{Command, Context, EventHandler, Interaction, Message, Ready},
    async_trait,
};

use crate::{bot::chat::ChatProcs, bot::cmd::cmds::Cmds, qry};

pub struct Trol;

#[async_trait]
impl EventHandler for Trol {
    async fn ready(&self, ctx: Context, ready: Ready) {
        println!("{} is online", ready.user.name);

        // Create commands.
        qry!(Command::set_global_commands(&ctx.http, crate::cmd::cmds::Cmds::creates()).await);
    }

    async fn message(&self, ctx: Context, msg: Message) {
        Cmds::run(&ctx, &msg).await;
        ChatProcs::run(&ctx, &msg).await;
    }

    async fn interaction_create(&self, ctx: Context, interaction: Interaction) {
        if let Interaction::Command(cmd) = interaction {
            crate::cmd::cmds::Cmds::respond(&cmd.data.name, &ctx, &cmd).await
        }
    }
}
