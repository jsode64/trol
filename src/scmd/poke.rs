use rand::{Rng, rng};
use serenity::all::{
    CommandInteraction, Context, CreateCommand, CreateEmbed, CreateInteractionResponseFollowup,
    async_trait,
};

use crate::new_slash_cmd;

use super::{SlashCmd, default_scmd_create, default_scmd_respond};

/// The number of Pokémon.
const NUM_POKEMON: usize = 1025;

/// The URL to the `pokemon.com` image sources without the index number and `.png` tag.
const IMG_URL: &str = "https://www.pokemon.com/static-assets/content-assets/cms2/img/pokedex/full/";

/// Returns a URL to an image of a random Pokémon from `pokemon.com`.
fn get_random_url() -> String {
    let n = rng().random_range(1..=NUM_POKEMON);
    format!("{IMG_URL}{:03}.png", n)
}

fn response(_: &Context, _: &CommandInteraction) -> CreateInteractionResponseFollowup {
    let url = get_random_url();
    CreateInteractionResponseFollowup::new().embed(CreateEmbed::new().image(url))
}

new_slash_cmd!(
    Poke,
    "poke",
    "Get an image of a random Pokémon",
    default_scmd_create,
    response,
    default_scmd_respond
);
