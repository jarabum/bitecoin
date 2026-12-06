mod block;
mod blockchain;
mod helpful_stuff;
mod transaction;
mod wallet;

use crate::block::Block;
use crate::blockchain::Blockchain;
use crate::transaction::OutPoint;
use crate::transaction::OutputTx;
use crate::transaction::Transaction;
use crate::wallet::Wallet;

use std::collections::HashMap;

// just some testing stuff for now
fn main() {
    println!("bitecoin\n");

    let wallet = Wallet::new();

    println!("wallet private key: {}", wallet.priv_key);
    println!("wallet public key: {}", wallet.pub_key);
    println!("wallet address: {}\n", wallet.address);

    let spendable: Vec<(OutPoint, OutputTx)> = Vec::from([
        (
            OutPoint {
                tx_id: String::from("ab12..."),
                index: 0,
            },
            OutputTx {
                amount: helpful_stuff::to_satoshi(10).expect("amount too large"),
                recipient: wallet.address.clone(),
            },
        ),
        (
            OutPoint {
                tx_id: String::from("cd34..."),
                index: 1,
            },
            OutputTx {
                amount: helpful_stuff::to_satoshi(4).expect("amount too large"),
                recipient: wallet.address.clone(),
            },
        ),
    ]);

    let mut utxos: HashMap<(String, u32), OutputTx> = HashMap::new();

    utxos.insert(
        (String::from("ab12..."), 0),
        OutputTx {
            amount: helpful_stuff::to_satoshi(10).expect("amount too large"),
            recipient: wallet.address.clone(),
        },
    );
    utxos.insert(
        (String::from("cd34..."), 1),
        OutputTx {
            amount: helpful_stuff::to_satoshi(4).expect("amount too large"),
            recipient: wallet.address.clone(),
        },
    );

    let lookup = |tx_id: &str, index: u32| utxos.get(&(String::from(tx_id), index)).cloned();

    let mut blockchain = Blockchain::new();

    match Transaction::new(
        &wallet,
        "bite0122b086f0b8031378fed567f91ad5ac078e1d190734a6bc63",
        helpful_stuff::to_satoshi(10).expect("amount too large"),
        helpful_stuff::to_satoshi(1).expect("amount too large"),
        spendable,
    ) {
        Ok(tx) => {
            match tx.validate_tx(&lookup) {
                Ok(_) => println!("is transaction valid: true"),
                Err(e) => println!("error when validating transaction: {e}"),
            }

            // TODO: create a method in blockchain for this ---v that also checks the transaction
            match blockchain.add_to_mempool(tx, &lookup) {
                Ok(_) => println!("added transaction to mempool"),
                Err(e) => println!("error while adding transaction to the mempool: {e}"),
            }
            //println!("\nfull transaction payload: {}", tx.full_payload());
        }
        Err(e) => println!("error while creating transaction: {e}"),
    }

    let genesis_tx = Transaction::genesis_tx();

    match genesis_tx.validate_coinbase(0) {
        Ok(_) => println!("genesis tx is valid"),
        Err(e) => println!("error while verifying genesis tx: {e}"),
    }

    let coinbase_tx = Transaction::new_coinbase(
        "bite01dfc006cba2e19fd1e1423278427c9278286b60e39ed525ca",
        helpful_stuff::to_satoshi(45).expect("amount too large"),
        4,
    );

    match coinbase_tx.validate_coinbase(4) {
        Ok(_) => println!("coinbase tx is valid"),
        Err(e) => println!("error while verifying coinbase tx: {e}"),
    }

    println!("\nmining pending transactions");

    match blockchain.mine_block(wallet.address.as_str(), &lookup) {
        Ok(_) => println!("mined block: {:?}", blockchain.tip().unwrap()),
        Err(e) => println!("error while mining block: {e}"),
    }

    let mut random_block = Block::new(
        2,
        blockchain.tip().unwrap().get_hash(),
        vec![Transaction::new_coinbase(
            "bite01dcc75cce1a59f2a301e92d0814c4053ba93c5d35f589f161",
            50,
            2,
        )],
        4,
    );

    println!("\nmining random block");
    random_block.mine();

    println!("mined block: {:?}", random_block);

    match random_block.validate_block(blockchain.tip().unwrap(), &lookup) {
        Ok(_) => println!("random block is valid"),
        Err(e) => println!("error while validating random block: {e}"),
    }

    //println!("\nlatest block: {:?}", blockchain.tip());
    //println!("blockchain height: {}", blockchain.height());
    //println!("blockchain block 0: {:?}", blockchain.get_block(0));
    //println!("is blockchain valid: {}", blockchain.is_valid());
}
