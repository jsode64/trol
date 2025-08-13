use serenity::{
    all::{Context, EditMember, Message, UserId},
    async_trait,
};

use crate::{new_chat_cmd, qry};

use super::Cmd;

/// Brandon's user ID.
const BRANDON_ID: UserId = UserId::new(420391667871252493);

async fn respond(ctx: &Context, msg: &Message) {
    // Change brandon's name to the code.
    if let Some(guild_id) = msg.guild_id {
        let name = msg.content[5..].to_uppercase();
        let edit = EditMember::new().nickname(name);
        qry!(guild_id.edit_member(&ctx.http, BRANDON_ID, edit,).await);
    }
}

new_chat_cmd!(Btd, "!btd ", respond);
