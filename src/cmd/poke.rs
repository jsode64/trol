use rand::{Rng, rng};
use serenity::all::{CommandInteraction, Context, CreateEmbed, CreateInteractionResponseFollowup};

use crate::cmd::cmds::Cmd;

/// The number of Pokémon.
const NUM_POKEMON: usize = 1025;

/// The URL to the `pokemon.com` image sources without the index number and `.png` tag.
const IMG_URL: &str = "https://www.pokemon.com/static-assets/content-assets/cms2/img/pokedex/full/";

fn respond(_: &Context, _: &CommandInteraction) -> CreateInteractionResponseFollowup {
    CreateInteractionResponseFollowup::new().embed(CreateEmbed::new().image(format!(
        "{IMG_URL}{:03}.png",
        rng().random_range(1..=NUM_POKEMON),
    )))
}

pub static POKE: Cmd = Cmd::new("poke", "Get a random Pokémon", respond);
