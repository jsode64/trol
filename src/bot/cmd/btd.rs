use serenity::{
    all::{Context, EditMember, Message, UserId},
    async_trait,
};

use crate::{new_cmd, qry};

use super::Cmd;

/// Brandon's user ID.
const BRANDON_ID: UserId = UserId::new(420391667871252493);

async fn respond(ctx: &Context, msg: &Message) {
    // Change brandon's name to the code.
    if let Some(guild_id) = msg.guild_id {
        qry!(
            guild_id
                .edit_member(
                    &ctx.http,
                    BRANDON_ID,
                    EditMember::new().nickname(msg.content[5..].to_uppercase()),
                )
                .await
        );
    }
}

new_cmd!(Btd, "btd", respond);
