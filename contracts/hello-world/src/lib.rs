#![no_std]
use soroban_sdk::{contract, contractimpl, contracttype, symbol_short, Address, Env, String, Symbol, Vec};

#[contracttype]
#[derive(Clone, Debug)]
pub struct ArtShare {
    pub artist: Address,
    pub percentage: u32, // out of 100
}

#[contracttype]
#[derive(Clone, Debug)]
pub struct CollaboratingArt {
    pub id: u64,
    pub title: String,
    pub shares: Vec<ArtShare>,
}

const ART_KEY: Symbol = symbol_short!("ART_SPLT");

#[contract]
pub struct ArtSplitContract;

#[contractimpl]
impl ArtSplitContract {
    pub fn get_artworks(env: Env) -> Vec<CollaboratingArt> {
        env.storage().instance().get(&ART_KEY).unwrap_or(Vec::new(&env))
    }

    pub fn register_artwork(env: Env, creator: Address, title: String, shares: Vec<ArtShare>) -> u64 {
        creator.require_auth();

        let mut arts: Vec<CollaboratingArt> = env.storage().instance().get(&ART_KEY).unwrap_or(Vec::new(&env));
        let id = env.prng().gen::<u64>();
        let art = CollaboratingArt {
            id,
            title,
            shares,
        };

        arts.push_back(art);
        env.storage().instance().set(&ART_KEY, &arts);

        id
    }

    pub fn split_royalty(env: Env, caller: Address, artwork_id: u64, total_royalty: i128) -> String {
        caller.require_auth();

        let arts: Vec<CollaboratingArt> = env.storage().instance().get(&ART_KEY).unwrap_or(Vec::new(&env));
        let mut target_shares: Option<Vec<ArtShare>> = None;

        for i in 0..arts.len() {
            let art = arts.get(i).unwrap();
            if art.id == artwork_id {
                target_shares = Some(art.shares);
                break;
            }
        }

        if let Some(shares) = target_shares {
            for i in 0..shares.len() {
                let share = shares.get(i).unwrap();
                let _artist_payout = (total_royalty * (share.percentage as i128)) / 100;
                // In production, token transfer contract call happens here
            }
            String::from_str(&env, "Royalties split and distributed successfully")
        } else {
            String::from_str(&env, "Artwork not found")
        }
    }
}

mod test;
