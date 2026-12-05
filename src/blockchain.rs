use crate::block::Block;
use crate::block::get_block_reward;
use crate::transaction::{OutputTx, Transaction};

// main blockchain struct
#[derive(Debug)]
pub struct Blockchain {
    chain: Vec<Block>,
    mempool: Vec<Transaction>,
    pub difficulty: usize,
}

impl Blockchain {
    // use this to initiate the blockchain
    pub fn new() -> Self {
        Blockchain {
            chain: vec![Block::genesis_block()],
            mempool: Vec::new(),
            difficulty: 4,
        }
    }

    // use this to add a block
    pub fn add_block(
        &mut self,
        block: Block,
        lookup: &dyn Fn(&str, u32) -> Option<OutputTx>,
    ) -> Result<(), String> {
        block.validate_block(self.tip().ok_or("blockchain is empty")?, lookup)?;
        self.chain.push(block);
        Ok(())
    }

    // this returns the latest block
    pub fn tip(&self) -> Option<&Block> {
        self.chain.last()
    }

    // this returns the chain height
    pub fn height(&self) -> usize {
        self.chain.len() - 1
    }

    // this returns a block at a specific height
    pub fn get_block(&self, height: usize) -> Option<&Block> {
        self.chain.get(height)
    }

    // this adds a transaction to the mempool
    pub fn add_to_mempool(
        &mut self,
        tx: Transaction,
        lookup: &dyn Fn(&str, u32) -> Option<OutputTx>,
    ) -> Result<(), String> {
        tx.validate_tx(lookup)?;
        self.mempool.push(tx);
        Ok(())
    }

    // this returns true if the blockchain is valid
    // TODO: make this check the transactions and everything in the block
    pub fn is_valid(&self) -> bool {
        for i in 1..self.chain.len() {
            let previous = &self.chain[i - 1];
            let current = &self.chain[i];

            if current.prev_hash != previous.hash {
                return false;
            }

            if current.hash != current.get_hash() {
                return false;
            }

            if !current
                .hash
                .starts_with("0".repeat(current.difficulty).as_str())
            {
                return false;
            }

            if current.height != previous.height + 1 {
                return false;
            }

            if current.tx_hash != current.get_tx_hash() {
                return false;
            }
        }

        true
    }

    // this mines a block adds it to the blockchain and returns it
    pub fn mine_block(
        &mut self,
        miner_addr: &str,
        lookup: &dyn Fn(&str, u32) -> Option<OutputTx>,
    ) -> Result<(), String> {
        let tip = self.tip().ok_or("chain is empty")?;
        let height: u32 = tip.height + 1;
        let prev_hash = tip.hash.clone();

        let mut fees: u128 = 0;
        for tx in &self.mempool {
            fees = fees
                .checked_add(tx.get_fee(lookup)?)
                .ok_or("fee overflow")?;
        }

        let amount = get_block_reward(height)
            .checked_add(fees)
            .ok_or("amount overflow")?;
        let coinbase = Transaction::new_coinbase(miner_addr, amount, height);

        let mut txs = vec![coinbase];
        txs.extend(std::mem::take(&mut self.mempool));

        let mut block = Block::new(height, prev_hash, txs, self.difficulty);
        block.mine();

        match self.add_block(block, lookup) {
            Ok(_) => Ok(()),
            Err(e) => Err(format!("error while adding block to the blockchain: {e}")),
        }
    }
}
