use rand::{Rng, rng};
use serenity::all::{CommandInteraction, Context, CreateInteractionResponseFollowup};

use crate::cmd::cmds::Cmd;

fn respond(_: &Context, _: &CommandInteraction) -> CreateInteractionResponseFollowup {
    let x = rng().random_range(0..6);

    CreateInteractionResponseFollowup::new().content(format!(
        "*Flips a coin...*\n{}",
        if x == 0 {
            // 1 in 7:
            "*The coin lands perfectly on its rim.*"
        } else if x < 3 {
            // 3 in 7;
            "\"Heads!\""
        } else {
            // 3 in 7:
            "\"Tails!\""
        }
    ))
}

pub static COIN: Cmd = Cmd::new("coin", "Flip a coin for heads or tails", respond);
