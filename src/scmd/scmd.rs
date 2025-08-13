use inventory::{collect, iter};
use serenity::{
    all::{CommandInteraction, Context, CreateCommand, CreateInteractionResponseFollowup},
    async_trait,
};

use crate::qry;

/// A command activated via slash, for example typing `"/foo"`.
#[async_trait]
pub trait SlashCmd: Send + Sync {
    /// Returns the command's name.
    fn name(&self) -> &'static str;

    /// Returns the command's description.
    fn description(&self) -> &'static str;

    /// Returns the command's `CreateCommand`.
    fn create(&self) -> CreateCommand;

    /// Returns the command's response.
    fn response(
        &self,
        ctx: &Context,
        cmd: &CommandInteraction,
    ) -> CreateInteractionResponseFollowup;

    /// Runs the command.
    async fn respond(&self, ctx: &Context, cmd: &CommandInteraction);
}

/// Returns a vector of all slash command `CreateCommand`s.
pub fn scmd_creates() -> Vec<CreateCommand> {
    iter::<&'static dyn SlashCmd>
        .into_iter()
        .map(|scmd| scmd.create())
        .collect()
}

/// Finds the called command and runs it.
pub async fn run_scmd(ctx: &Context, cmd: &CommandInteraction) {
    // Find the called command.
    let scmd = iter::<&'static dyn SlashCmd>
        .into_iter()
        .find(|scmd| scmd.name() == cmd.data.name);

    // Run the command.
    if let Some(scmd) = scmd {
        scmd.respond(ctx, cmd).await;
    }
}

/// The default slash command create function. Only provides a name and description.
pub fn default_scmd_create(scmd: &impl SlashCmd) -> CreateCommand {
    CreateCommand::new(scmd.name()).description(scmd.description())
}

/// The default slash command response function. Gets the response and responds in the same chat.
pub async fn default_scmd_respond(scmd: &impl SlashCmd, ctx: &Context, cmd: &CommandInteraction) {
    qry!(cmd.defer(&ctx.http).await);

    let response = scmd.response(ctx, cmd);
    qry!(cmd.create_followup(&ctx.http, response).await);
}

// Collect all commands.
collect!(&'static dyn SlashCmd);

/// Creates a command with the given name description and functionality.
#[macro_export]
macro_rules! new_slash_cmd {
    ($t:ident, $name:expr, $description:expr, $create:expr, $response:expr, $respond:expr) => {
        pub struct $t;

        #[async_trait]
        impl SlashCmd for $t {
            fn name(&self) -> &'static str {
                $name
            }

            fn description(&self) -> &'static str {
                $description
            }

            fn create(&self) -> CreateCommand {
                $create(self)
            }

            fn response(
                &self,
                ctx: &Context,
                cmd: &CommandInteraction,
            ) -> CreateInteractionResponseFollowup {
                $response(ctx, cmd)
            }

            async fn respond(&self, ctx: &Context, cmd: &CommandInteraction) {
                $respond(self, ctx, cmd).await;
            }
        }

        inventory::submit! { &$t as &dyn SlashCmd }
    };
}
