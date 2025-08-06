use rand::{rng, seq::IndexedRandom};
use serenity::{
    all::{Context, Message},
    async_trait,
};

use crate::{chat_proc, qry};

use super::ChatProc;

/// Possible reactions.
const REACTIONS: [char; 4] = ['👎', '💔', '🙁', '❌'];

async fn run(ctx: &Context, msg: &Message) {
    // Only shame Palma.
    if msg.author.name != "tuftydragon943" {
        return;
    }

    // React with a random glazing reaction.
    let &reaction = REACTIONS.choose(&mut rng()).unwrap();
    qry!(msg.react(&ctx.http, reaction).await);
}

chat_proc!(Glaze, run);
