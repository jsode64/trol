use rand::{rng, seq::IndexedRandom};
use serenity::{
    all::{Context, Message},
    async_trait,
};

use crate::{new_chat_proc, qry};

use super::Proc;

/// Possible reactions.
const REACTIONS: [char; 4] = ['👎', '💔', '🙁', '❌'];

async fn run(ctx: &Context, msg: &Message) {
    // Only shame Palma.
    if msg.author.name == "tuftydragon943" {
        // React with a random shaming reaction.
        let reaction = *REACTIONS.choose(&mut rng()).unwrap();
        qry!(msg.react(&ctx.http, reaction).await);
    }
}

new_chat_proc!(Shame, run);
