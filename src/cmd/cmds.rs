use serenity::all::{
    CommandInteraction, Context, CreateCommand, CreateInteractionResponseFollowup,
};

use crate::{
    cmd::{coin::COIN, poke::POKE},
    qry,
};

pub type CmdRespondFn = fn(&Context, &CommandInteraction) -> CreateInteractionResponseFollowup;

/// A bot slash command.
#[derive(Clone, Copy, Debug)]
pub struct Cmd {
    /// Command name.
    name: &'static str,

    /// Command description.
    description: &'static str,

    /// Respond function.
    respond: CmdRespondFn,
}

pub struct Cmds;

impl Cmd {
    /// Returns a new command from the given information.
    pub const fn new(name: &'static str, description: &'static str, respond: CmdRespondFn) -> Self {
        Self {
            name,
            description,
            respond,
        }
    }

    /// Returns the command's creation info.
    pub fn create(&self) -> CreateCommand {
        CreateCommand::new(self.name).description(self.description)
    }
}

impl Cmds {
    /// Returns a vector of all commands' creates.
    pub fn creates() -> Vec<CreateCommand> {
        Self::CMDS.into_iter().map(|cmd| cmd.create()).collect()
    }

    /// Runs the response command to the given command name.
    pub async fn respond(name: &str, ctx: &Context, interaction: &CommandInteraction) {
        if let Some(cmd) = Self::CMDS.into_iter().find(|cmd| cmd.name == name) {
            let response = (cmd.respond)(ctx, interaction);

            qry!(interaction.defer(&ctx.http).await);
            qry!(interaction.create_followup(&ctx.http, response).await);
        }
    }

    /// A list of all slash commands.
    const CMDS: [Cmd; 2] = [COIN, POKE];
}
