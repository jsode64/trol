use serenity::all::{
    CommandInteraction, Context, CreateCommand, CreateEmbed, CreateInteractionResponseFollowup,
    async_trait,
};

use crate::new_slash_cmd;

use super::{SlashCmd, default_scmd_create, default_scmd_respond};

/// The URL for the GIF of Mr. Krabs opening the register to see no money then laughing.
const GIF_URL: &str = "https://media2.giphy.com/media/v1.Y2lkPTc5MGI3NjExazVlZGVyNms4Zjlmc3dkbXJjdHRkdHQ2MmcxMGYyNWVoNTl0NGdveSZlcD12MV9pbnRlcm5hbF9naWZfYnlfaWQmY3Q9Zw/PhnBTMC06cJ5OUs8Um/giphy.gif";

/// The message sent with the GIF.
const MSG: &str = "Arg arg arg arg arg!";

fn response(_: &Context, _: &CommandInteraction) -> CreateInteractionResponseFollowup {
    CreateInteractionResponseFollowup::new()
        .embed(CreateEmbed::new().image(GIF_URL))
        .content(MSG)
}

new_slash_cmd!(
    Arg,
    "arg",
    "And there's no money in here!",
    default_scmd_create,
    response,
    default_scmd_respond
);
