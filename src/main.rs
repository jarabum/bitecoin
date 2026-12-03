mod block;
mod blockchain;
mod helpful_stuff;
mod transaction;
mod wallet;
// TODO: change the code to use Transaction instead of transaction::Transaction etc.

use std::collections::HashMap;

// just some testing stuff for now
fn main() {
    println!("bitecoin\n");

    let wallet = wallet::Wallet::new();

    println!("wallet private key: {}", wallet.priv_key);
    println!("wallet public key: {}", wallet.pub_key);
    println!("wallet address: {}\n", wallet.address);

    let spendable: Vec<(transaction::OutPoint, transaction::OutputTx)> = Vec::from([
        (
            transaction::OutPoint {
                tx_id: String::from("ab12..."),
                index: 0,
            },
            transaction::OutputTx {
                amount: helpful_stuff::to_satoshi(10).expect("amount too large"),
                recipient: wallet.address.clone(),
            },
        ),
        (
            transaction::OutPoint {
                tx_id: String::from("cd34..."),
                index: 1,
            },
            transaction::OutputTx {
                amount: helpful_stuff::to_satoshi(4).expect("amount too large"),
                recipient: wallet.address.clone(),
            },
        ),
    ]);

    let mut utxos: HashMap<(String, u32), transaction::OutputTx> = HashMap::new();

    utxos.insert(
        (String::from("ab12..."), 0),
        transaction::OutputTx {
            amount: helpful_stuff::to_satoshi(10).expect("amount too large"),
            recipient: wallet.address.clone(),
        },
    );
    utxos.insert(
        (String::from("cd34..."), 1),
        transaction::OutputTx {
            amount: helpful_stuff::to_satoshi(4).expect("amount too large"),
            recipient: wallet.address.clone(),
        },
    );

    let lookup = |tx_id: &str, index: u32| utxos.get(&(String::from(tx_id), index)).cloned();

    let mut blockchain = blockchain::Blockchain::new();

    match transaction::Transaction::new(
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
            blockchain.mempool.insert(0, tx);
            //println!("\nfull transaction payload: {}", tx.full_payload());
        }
        Err(e) => println!("error while creating transaction: {e}"),
    }

    println!("\nmining pending transactions");
    blockchain
        .mine_block(wallet.address.as_str(), &lookup)
        .expect("invalid transaction data");

    println!("mined block: {:?}", blockchain.tip());

    //println!("\nlatest block: {:?}", blockchain.tip());
    //println!("blockchain height: {}", blockchain.height());
    //println!("blockchain block 0: {:?}", blockchain.get_block(0));
    //println!("is blockchain valid: {}", blockchain.is_valid());
}
