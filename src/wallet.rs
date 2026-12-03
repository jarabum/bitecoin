use crate::helpful_stuff;

// wallet struct
pub struct Wallet {
    pub pub_key: String,
    pub priv_key: String,
    pub address: String,
}

impl Wallet {
    // use this to create a new wallet
    pub fn new() -> Self {
        let priv_key = helpful_stuff::generate_priv_key();
        let pub_key = helpful_stuff::get_pub_key(priv_key.as_str());

        let mut wallet = Wallet {
            pub_key,
            priv_key,
            address: String::new(),
        };

        wallet.set_address();

        wallet
    }

    // this gets an address from a public key hex and sets address to it
    pub fn set_address(&mut self) {
        self.address = helpful_stuff::get_address(self.pub_key.as_str())
    }

    // this signs some data and returns it
    pub fn sign(&self, data: &str) -> String {
        helpful_stuff::sign(self.priv_key.as_str(), data)
    }
}
