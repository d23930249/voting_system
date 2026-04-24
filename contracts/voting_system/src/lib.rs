#![no_std]
use soroban_sdk::{contract, contractimpl, Address, Env, Map, Vec, String};

#[contract]
pub struct VotingSystem;

#[contractimpl]
impl VotingSystem {
    /// Initialize the contract
    pub fn init(env: Env) {
        if env.storage().instance().get::<_, bool>(&"initialized").is_some() {
            panic!("Already initialized");
        }
        env.storage().instance().set(&"initialized", &true);
    }

    /// Admin creates a vote with the given parameters
    pub fn create_vote(
        env: Env,
        admin: Address,
        vote_id: u64,
        question: String,
        options: Vec<String>,
        close_time: u64,
    ) {
        admin.require_auth();

        let mut vote_questions: Map<u64, String> = env
            .storage()
            .instance()
            .get(&"vote_questions")
            .unwrap_or(Map::new(&env));

        if vote_questions.contains_key(vote_id) {
            panic!("Vote already exists");
        }

        vote_questions.set(vote_id, question);
        env.storage().instance().set(&"vote_questions", &vote_questions);

        let mut vote_options: Map<u64, Vec<String>> = env
            .storage()
            .instance()
            .get(&"vote_options")
            .unwrap_or(Map::new(&env));
        vote_options.set(vote_id, options);
        env.storage().instance().set(&"vote_options", &vote_options);

        let mut vote_close_times: Map<u64, u64> = env
            .storage()
            .instance()
            .get(&"vote_close_times")
            .unwrap_or(Map::new(&env));
        vote_close_times.set(vote_id, close_time);
        env.storage().instance().set(&"vote_close_times", &vote_close_times);

        let mut vote_resolved: Map<u64, bool> = env
            .storage()
            .instance()
            .get(&"vote_resolved")
            .unwrap_or(Map::new(&env));
        vote_resolved.set(vote_id, false);
        env.storage().instance().set(&"vote_resolved", &vote_resolved);
    }

    /// User casts a vote for a given option index
    pub fn cast_vote(env: Env, voter: Address, vote_id: u64, option_index: u32) -> bool {
        voter.require_auth();

        let vote_close_times: Map<u64, u64> = env
            .storage()
            .instance()
            .get(&"vote_close_times")
            .unwrap_or(Map::new(&env));

        let close_time = vote_close_times.get(vote_id).unwrap_or(0);

        if env.ledger().timestamp() > close_time {
            panic!("Vote has closed");
        }

        let vote_options: Map<u64, Vec<String>> = env
            .storage()
            .instance()
            .get(&"vote_options")
            .unwrap_or(Map::new(&env));

        let options = vote_options.get(vote_id).unwrap_or(Vec::new(&env));

        if option_index >= options.len() {
            panic!("Invalid option index");
        }

        let vote_resolved: Map<u64, bool> = env
            .storage()
            .instance()
            .get(&"vote_resolved")
            .unwrap_or(Map::new(&env));

        if vote_resolved.get(vote_id).unwrap_or(true) {
            panic!("Vote is closed");
        }

        let mut voters: Map<(u64, Address), bool> = env
            .storage()
            .instance()
            .get(&"voters")
            .unwrap_or(Map::new(&env));

        let voter_key = (vote_id, voter.clone());
        if voters.get(voter_key.clone()).unwrap_or(false) {
            panic!("Already voted");
        }

        voters.set(voter_key, true);
        env.storage().instance().set(&"voters", &voters);

        let mut vote_counts: Map<(u64, u32), u64> = env
            .storage()
            .instance()
            .get(&"vote_counts")
            .unwrap_or(Map::new(&env));

        let count_key = (vote_id, option_index);
        let current_count = vote_counts.get(count_key.clone()).unwrap_or(0);
        vote_counts.set(count_key, current_count + 1);
        env.storage().instance().set(&"vote_counts", &vote_counts);

        true
    }

    /// Get vote results: returns (question, options, vote_counts, closed)
    pub fn get_vote_results(
        env: Env,
        vote_id: u64,
    ) -> (String, Vec<String>, Map<u32, u64>, bool) {
        let vote_questions: Map<u64, String> = env
            .storage()
            .instance()
            .get(&"vote_questions")
            .unwrap_or(Map::new(&env));

        let question = vote_questions.get(vote_id).unwrap_or(String::from_str(&env, ""));

        let vote_options: Map<u64, Vec<String>> = env
            .storage()
            .instance()
            .get(&"vote_options")
            .unwrap_or(Map::new(&env));

        let options = vote_options.get(vote_id).unwrap_or(Vec::new(&env));

        let vote_close_times: Map<u64, u64> = env
            .storage()
            .instance()
            .get(&"vote_close_times")
            .unwrap_or(Map::new(&env));

        let close_time = vote_close_times.get(vote_id).unwrap_or(0);

        let vote_resolved: Map<u64, bool> = env
            .storage()
            .instance()
            .get(&"vote_resolved")
            .unwrap_or(Map::new(&env));

        let resolved = vote_resolved.get(vote_id).unwrap_or(true);

        let vote_counts: Map<(u64, u32), u64> = env
            .storage()
            .instance()
            .get(&"vote_counts")
            .unwrap_or(Map::new(&env));

        let mut results: Map<u32, u64> = Map::new(&env);
        let options_len = options.len();
        let mut i: u32 = 0;
        while i < options_len {
            let count = vote_counts.get((vote_id, i)).unwrap_or(0);
            results.set(i, count);
            i += 1;
        }

        let closed = resolved || env.ledger().timestamp() > close_time;

        (question, options, results, closed)
    }

    /// Check if a voter has already voted on a specific vote
    pub fn has_voted(env: Env, vote_id: u64, voter: Address) -> bool {
        let voters: Map<(u64, Address), bool> = env
            .storage()
            .instance()
            .get(&"voters")
            .unwrap_or(Map::new(&env));

        voters.get((vote_id, voter)).unwrap_or(false)
    }
}
