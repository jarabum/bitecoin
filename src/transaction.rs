use std::collections::HashSet;

use crate::{helpful_stuff, wallet::Wallet};

// main transaction struct
#[derive(Debug)]
pub struct Transaction {
    pub inputs: Vec<InputTx>,
    pub outputs: Vec<OutputTx>,
    pub timestamp: u64,
    pub id: String,
    pub coinbase_height: Option<u32>,
}

// input transaction struct
#[derive(Debug)]
pub struct InputTx {
    pub prev_tx_id: String,
    pub output_index: u32,
    pub pub_key: String,
    pub signature: String,
}

// output transaction struct
#[derive(Debug, Clone)]
pub struct OutputTx {
    pub recipient: String,
    pub amount: u128,
}

// output point struct (used to tell which output transaction we are using)
#[derive(Debug)]
pub struct OutPoint {
    pub tx_id: String,
    pub index: u32,
}

impl Transaction {
    pub fn new(
        sender_wallet: &Wallet,
        receiver_addr: &str,
        amount: u128,
        fee: u128,
        spendable: Vec<(OutPoint, OutputTx)>,
    ) -> Result<Self, String> {
        if amount == 0 {
            return Err("amount must be > 0".into());
        }

        if !helpful_stuff::verify_address(receiver_addr) {
            return Err("error when verifying receiver address".into());
        }

        let needed = amount.checked_add(fee).ok_or("amount overflow")?;

        let mut selected = Vec::new();
        let mut total: u128 = 0;

        for (outpoint, output) in spendable {
            total = total.checked_add(output.amount).ok_or("overflow")?;
            selected.push(outpoint);
            if total >= needed {
                break;
            }
        }

        if total < needed {
            return Err("insufficient funds".into());
        }

        let mut outputs = vec![OutputTx {
            amount,
            recipient: String::from(receiver_addr),
        }];

        let change = total - needed;

        if change > 0 {
            outputs.push(OutputTx {
                amount: change,
                recipient: sender_wallet.address.to_string(),
            });
        }

        let inputs = selected
            .into_iter()
            .map(|op| InputTx {
                prev_tx_id: op.tx_id,
                output_index: op.index,
                pub_key: sender_wallet.pub_key.clone(),
                signature: String::new(),
            })
            .collect();

        let mut transaction = Transaction {
            inputs,
            outputs,
            timestamp: helpful_stuff::get_time(),
            id: String::new(),
            coinbase_height: None,
        };

        transaction.sign(sender_wallet);
        transaction.id = transaction.get_id();
        Ok(transaction)
    }

    // this returns true if the transaction is a coinbase transaction
    pub fn is_coinbase(&self) -> bool {
        if !self.inputs.is_empty() {
            return false;
        }

        if self.outputs.len() != 1 {
            return false;
        }

        if self.coinbase_height.is_none() {
            return false;
        }

        true
    }

    // this creates a new coinbase transaction
    pub fn new_coinbase(miner_addr: &str, amount: u128, height: u32) -> Self {
        let mut tx = Transaction {
            inputs: vec![], // nothing is being spent
            outputs: vec![OutputTx {
                recipient: miner_addr.to_string(),
                amount,
            }],
            timestamp: helpful_stuff::get_time(),
            id: String::new(),
            coinbase_height: Some(height),
        };

        tx.id = tx.get_id();

        tx
    }

    // use this to create a genesis transaction
    pub fn genesis_tx() -> Self {
        let mut tx = Transaction {
            inputs: vec![],
            outputs: vec![OutputTx {
                recipient: String::from("bite019296a8267f37029ee398f28d2fb9405ea9c097925399e727"),
                amount: helpful_stuff::to_satoshi(50).expect("invalid amount"),
            }],
            timestamp: 123456, // TODO: change this timestamp
            id: String::new(),
            coinbase_height: Some(0),
        };

        tx.id = tx.get_id();

        tx
    }

    // this returns a String that then gets signed by the wallet
    pub fn signing_payload(&self) -> String {
        let mut payload = String::new();

        for i in &self.inputs {
            payload += &format!("in:{}:{};", i.prev_tx_id, i.output_index);
        }

        for o in &self.outputs {
            payload += &format!("out:{}:{};", o.recipient, o.amount);
        }

        if let Some(h) = self.coinbase_height {
            payload += &format!("cb:{};", h);
        }

        payload += &format!("t:{}", self.timestamp);
        payload
    }

    pub fn full_payload(&self) -> String {
        let mut payload = String::new();

        for i in &self.inputs {
            payload += &format!(
                "in:{}:{}:{}:{};",
                i.prev_tx_id, i.output_index, i.pub_key, i.signature
            );
        }

        for o in &self.outputs {
            payload += &format!("out:{}:{};", o.recipient, o.amount);
        }

        if let Some(h) = self.coinbase_height {
            payload += &format!("cb:{};", h);
        }

        payload += &format!("t:{}", self.timestamp);
        payload
    }

    // this returns the id of the transaction
    pub fn get_id(&self) -> String {
        helpful_stuff::hash(self.full_payload().as_str())
    }

    // this signs every input transaction
    pub fn sign(&mut self, wallet: &Wallet) {
        let signature = wallet.sign(self.signing_payload().as_str());
        for input in &mut self.inputs {
            input.signature = signature.clone();
        }
    }

    // this returns the transaction fee
    pub fn get_fee(&self, lookup: &dyn Fn(&str, u32) -> Option<OutputTx>) -> Result<u128, String> {
        let mut total_inputs: u128 = 0;
        let mut total_outputs: u128 = 0;

        for i in &self.inputs {
            let output = lookup(i.prev_tx_id.as_str(), i.output_index)
                .ok_or("input references unknown output")?;

            total_inputs = total_inputs
                .checked_add(output.amount)
                .ok_or("amount overflow")?;
        }

        for o in &self.outputs {
            total_outputs = total_outputs
                .checked_add(o.amount)
                .ok_or("amount overflow")?;
        }

        let return_val = total_inputs
            .checked_sub(total_outputs)
            .ok_or("outputs are bigger than inputs")?;

        Ok(return_val)
    }

    // this validates a transaction and returns Ok(()) if its valid
    pub fn validate_tx(
        &self,
        lookup: &dyn Fn(&str, u32) -> Option<OutputTx>,
    ) -> Result<(), String> {
        if self.id != self.get_id() {
            return Err("invalid transaction id".into());
        }

        if self.coinbase_height.is_some() {
            return Err("transaction has a coinbase height".into());
        }

        if self.outputs.is_empty() {
            return Err("outputs are empty".into());
        }

        let mut total_outputs: u128 = 0;

        for o in &self.outputs {
            if o.amount == 0 {
                return Err("output amount is 0".into());
            }

            if !helpful_stuff::verify_address(o.recipient.as_str()) {
                return Err("output leads to an invalid address".into());
            }

            total_outputs = total_outputs
                .checked_add(o.amount)
                .ok_or("output amount overflow")?;
        }

        if self.inputs.is_empty() {
            return Err("inputs are empty".into());
        }

        let mut checked_inputs: HashSet<(String, u32)> = HashSet::new();
        let mut total_inputs: u128 = 0;
        let signing_payload = self.signing_payload();

        for i in &self.inputs {
            if !checked_inputs.insert((i.prev_tx_id.clone(), i.output_index)) {
                return Err("duplicate inputs inside transaction".into());
            }

            let output =
                lookup(&i.prev_tx_id, i.output_index).ok_or("input references unknown output")?;

            if i.pub_key.len() != 64 || !i.pub_key.bytes().all(|b| b.is_ascii_hexdigit()) {
                return Err("invalid public key format".into());
            }

            let expected_address = helpful_stuff::get_address(i.pub_key.as_str());

            if output.recipient != expected_address {
                return Err("input does not belong to this wallet".into());
            }

            total_inputs = total_inputs
                .checked_add(output.amount)
                .ok_or("input amount overflow")?;

            if !helpful_stuff::verify_signature(
                i.pub_key.as_str(),
                i.signature.as_str(),
                signing_payload.as_str(),
            ) {
                return Err("invalid signature".into());
            }
        }

        if total_inputs < total_outputs {
            return Err("outputs exceed inputs".into());
        }

        Ok(())
    }

    // this validates a coinbase transaction and returns Ok(()) if its valid
    pub fn validate_coinbase(&self, current_block_height: u32) -> Result<(), String> {
        if !self.is_coinbase() {
            return Err("transaction isnt a coinbase transaction".into());
        }

        if self.id != self.get_id() {
            return Err("invalid transaction id".into());
        }

        if current_block_height != self.coinbase_height.unwrap() {
            return Err("invalid coinbase height".into());
        }

        let mut total_outputs: u128 = 0;

        for o in &self.outputs {
            if o.amount == 0 {
                return Err("output amount is 0".into());
            }

            if !helpful_stuff::verify_address(o.recipient.as_str()) {
                return Err("output leads to an invalid address".into());
            }

            total_outputs = total_outputs
                .checked_add(o.amount)
                .ok_or("output amount overflow")?;
        }

        Ok(())
    }
}
