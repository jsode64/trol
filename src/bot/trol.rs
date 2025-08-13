use serenity::{
    all::{Command, Context, EventHandler, Interaction, Message, Ready},
    async_trait,
};

use crate::{
    msg::process_msg,
    qry,
    scmd::{run_scmd, scmd_creates},
};

pub struct Trol;

#[async_trait]
impl EventHandler for Trol {
    async fn ready(&self, ctx: Context, _: Ready) {
        println!("Online");

        // Create commands.
        let creates = scmd_creates();
        qry!(Command::set_global_commands(&ctx.http, creates).await);
    }

    async fn message(&self, ctx: Context, msg: Message) {
        process_msg(&ctx, &msg).await;
    }

    async fn interaction_create(&self, ctx: Context, interaction: Interaction) {
        match interaction {
            Interaction::Command(cmd) => run_scmd(&ctx, &cmd).await,
            _ => {}
        }
    }
}
