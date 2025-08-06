use rand::{Rng, rng, seq::IndexedRandom};
use serenity::{
    all::{Context, Message},
    async_trait,
};

use crate::{chat_proc, qry};

use super::ChatProc;

/// Possible reactions.
static PASTAS: [&str; 6] = [
    "Your life literally is as valuable as a summer ant. I'm just gonna stomp you, you're gonna keep coming back, I'm gonna seal up all my cracks, you're gonna keep coming back, why? Cause you keep smelling the syrup, you worthless bitchass nigga! You're gonna stay on my dick until you die. You serve no purpose in life, your purpose in life is to be on my stream sucking on my dick daily. Your purpose in life is to be in that chat blowing a dick daily. Your life is nothing, you serve ZERO purpose. You should kill yourself, NOW! And give somebody else a piece of that oxygen and ozone layer that's covered up so we can breathe inside this blue trapped bubble. Cause what are you here for? To worship me? Kill yourself! I mean that with a hundred percent with a thousand percent.",
    "I'm seeing many bigoted comments down there so I just want to make this clear: any hate towards moderators will result in a permanent ban from this subreddit with no warning. This includes, but is not limited to, calling moderation a \"fake job\" or saying that we \"do it for free\". Moderation is one of the most useful jobs to society. Behave. Or get banned.",
    "I am a degree six zoosexual, sexually and emotionally attracted to tyrannosaurs and nothing else. Women don’t even do it for me. I am cursed to live my life in the misery that my most powerful emotional fantasies will never be even close to coming true. Life is like hell to me. I will never know true love.",
    "I had a similar experience with HBOX. He's always been my favorite player, so me and the boys traveled to Florida to go to a local he was supposed to be at. I ended up coming down with tonsillitis so I couldn't make it. OR SO I THOUGHT. My friends told HBOX that I was sick, and he came to our hotel room and face fucked all the tonsil stones out of my throat so I could make the local. My fucking GOAT.",
    "Own a musket for home defense, since that's what the founding fathers intended. Four ruffians break into my house. \"What the devil?\" As I grab my powdered wig and Kentucky rifle. Blow a golf ball sized hole through the first man, he's dead on the spot. Draw my pistol on the second man, miss him entirely because it's smoothbore and nails the neighbors dog. I have to resort to the cannon mounted at the top of the stairs loaded with grape shot, \"Tally ho lads\" the grape shot shreds two men in the blast, the sound and extra shrapnel set off car alarms. Fix bayonet and charge the last terrified rapscallion. He Bleeds out waiting on the police to arrive since triangular bayonet wounds are impossible to stitch up. Just as the founding fathers intended.",
    "And yes by the way, I DO have a Dr. House tattoo. And no, you cannot see it. It's for the twink's eyes only - And even they have to demonstrate that they're within 5 IQ points of my own (preferably lower) beforehand.",
];

async fn run(ctx: &Context, msg: &Message) {
    // 1 in 50 chance to occur.
    if !rng().random_ratio(1, 50) {
        return;
    }

    // Reply with a copypasta
    let &reaction = PASTAS.choose(&mut rng()).unwrap();
    qry!(msg.reply(&ctx.http, reaction).await);
}

chat_proc!(Pasta, run);
