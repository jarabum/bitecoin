use crate::{helpful_stuff, transaction::Transaction};

// block struct
#[derive(Debug)]
pub struct Block {
    pub height: u32,
    pub hash: String,
    pub prev_hash: String,
    pub nonce: u128,
    pub tx: Vec<Transaction>,
    pub tx_hash: String,
    pub timestamp: u64,
    pub difficulty: usize,
}

impl Block {
    // use this to create a new block
    pub fn new(height: u32, prev_hash: String, tx: Vec<Transaction>, difficulty: usize) -> Self {
        let mut block = Block {
            height,
            hash: String::new(),
            prev_hash,
            nonce: 0,
            tx,
            tx_hash: String::new(),
            timestamp: helpful_stuff::get_time(),
            difficulty,
        };

        block.hash_tx();
        block.hash = block.get_hash();

        block
    }

    // this creates a genesis block in the blockchain
    pub fn genesis_block() -> Self {
        let mut block = Block {
            height: 0,
            hash: String::from("000054aff3b8cfb2a70ad110f84b629c2731104e7be00493754b20ea108d421e"),
            prev_hash: "0".repeat(64),
            nonce: 164379,
            tx: vec![Transaction::genesis_tx()],
            tx_hash: String::new(),
            timestamp: 123456, // TODO: change this timestamp to something better
            difficulty: 4,
        };

        block.hash_tx();

        block
    }

    // this hashes the transactions
    pub fn hash_tx(&mut self) {
        self.tx_hash = self.get_tx_hash();
    }

    // this returns the transaction hash
    pub fn get_tx_hash(&self) -> String {
        let mut data = String::new();

        for tx in self.tx.iter() {
            data += &format!("tx:{};", tx.get_id().as_str());
        }

        helpful_stuff::hash(data.as_str())
    }

    // this returns the block hash
    pub fn get_hash(&self) -> String {
        helpful_stuff::hash(self.get_hashing_payload().as_str())
    }

    // this returns the hashing payload for the block
    pub fn get_hashing_payload(&self) -> String {
        let mut payload = String::new();

        payload += &format!(
            "h:{};ph:{};n:{};txh:{};t:{};d:{};",
            self.height, self.prev_hash, self.nonce, self.tx_hash, self.timestamp, self.difficulty,
        );

        payload
    }

    // this returns the mined hash of the block
    pub fn mine(&mut self) -> String {
        self.hash_tx();

        let hash = loop {
            let hash = self.get_hash();

            if hash.starts_with("0".repeat(self.difficulty).as_str()) {
                break hash;
            }

            match self.nonce.checked_add(1) {
                Some(next_nonce) => self.nonce = next_nonce,
                None => {
                    self.nonce = 0;
                    self.timestamp = helpful_stuff::get_time();
                }
            }
        };

        self.hash = hash.clone();

        hash
    }
}
