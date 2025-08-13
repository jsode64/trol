use rand::{rng, seq::IndexedRandom};
use serenity::all::{Context, Message, async_trait};

use crate::{new_chat_cmd, qry};

use super::Cmd;

/// All possible responses, taken directly from the episode.
const RESPONSES: [&str; 6] = [
    "Maybe someday.",
    "I don't think so.",
    "No.",
    "Yes.",
    "Try asking again.",
    "*No!*",
];

async fn respond(ctx: &Context, msg: &Message) {
    let response = *RESPONSES.choose(&mut rng()).unwrap();
    qry!(msg.reply(&ctx.http, response).await);
}

new_chat_cmd!(Conch, "!conch ", respond);
