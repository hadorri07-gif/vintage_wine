#![no_std]
use soroban_sdk::{contract, contractimpl, contracttype, Address, Env, Symbol, Vec};

/// Storage event recorded by a cellar attesting to environmental conditions.
#[contracttype]
#[derive(Clone)]
pub struct StorageEvent {
    /// Address of the cellar that recorded the event.
    pub cellar: Address,
    /// Short symbol describing the condition: e.g. "optimal", "humid", "dry".
    pub condition: Symbol,
    /// Unix timestamp of when the event was recorded.
    pub timestamp: u64,
}

/// Ownership transfer event recorded when a bottle changes hands.
#[contracttype]
#[derive(Clone)]
pub struct TransferEvent {
    /// Previous owner (seller).
    pub from: Address,
    /// New owner (buyer / collector).
    pub to: Address,
    /// Sale price in the smallest unit (e.g. stroops for XLM, or a stable token).
    pub price: i128,
    /// Unix timestamp of the transfer.
    pub timestamp: u64,
}

/// On-chain record for a single bottle (or case) identified by `serial`.
#[contracttype]
#[derive(Clone)]
pub struct Bottle {
    /// Vineyard that originally minted / registered the bottle.
    pub vineyard: Address,
    /// Grape varietal symbol, e.g. "cabernet", "pinot_noir".
    pub varietal: Symbol,
    /// Vintage year the grapes were harvested.
    pub vintage_year: u32,
    /// Number of bottles in the case (1 for an individual bottle).
    pub bottle_count: u32,
    /// Current owner of the bottle.
    pub current_owner: Address,
    /// True once the original vineyard has flagged the bottle as counterfeit.
    pub flagged: bool,
}

/// `vintage_wine` is a supply-chain provenance contract for fine wine.
/// Each bottle is registered on-chain by a vineyard, has its storage
/// conditions attested to by a network of cellars, and is tracked through
/// private sales between collectors — letting buyers verify authenticity
/// before they purchase.
#[contract]
pub struct VintageWine;

#[contractimpl]
impl VintageWine {
    /// Register a new bottle (or case) of wine on-chain. The vineyard
    /// authenticates the registration by signing the transaction. Each
    /// `serial` must be unique — re-registering an existing serial panics.
    pub fn register_bottle(
        env: Env,
        vineyard: Address,
        serial: u64,
        vintage_year: u32,
        varietal: Symbol,
        bottle_count: u32,
    ) {
        // Only the originating vineyard can register a bottle.
        vineyard.require_auth();

        if bottle_count == 0 {
            panic!("bottle_count must be greater than zero");
        }
        if vintage_year < 1900 || vintage_year > 2100 {
            panic!("vintage_year out of plausible range");
        }

        let key = (Symbol::new(&env, "bottle"), serial);
        if env.storage().instance().has(&key) {
            panic!("Bottle already registered for this serial");
        }

        let bottle = Bottle {
            vineyard: vineyard.clone(),
            varietal,
            vintage_year,
            bottle_count,
            current_owner: vineyard,
            flagged: false,
        };
        env.storage().instance().set(&key, &bottle);

        // Initialise the storage-event counter for this bottle.
        let count_key = (Symbol::new(&env, "evt_count"), serial);
        env.storage().instance().set(&count_key, &0u32);

        // Initialise the transfer-event counter for this bottle.
        let xfer_key = (Symbol::new(&env, "xfer_count"), serial);
        env.storage().instance().set(&xfer_key, &0u32);

        // Track the serial in the global registry so `list_serials` can
        // walk it without off-chain indexers having to guess.
        Self::remember_serial(&env, serial);
    }

    /// Record a storage event for a bottle. A cellar (wine storage facility)
    /// signs the transaction and attests to the conditions under which the
    /// bottle is being kept (humidity, temperature, light exposure, etc.).
    /// Returns the new total number of storage events recorded.
    pub fn record_storage(
        env: Env,
        cellar: Address,
        serial: u64,
        condition: Symbol,
        timestamp: u64,
    ) -> u32 {
        // The cellar is attesting — it must sign.
        cellar.require_auth();

        let key = (Symbol::new(&env, "bottle"), serial);
        if !env.storage().instance().has(&key) {
            panic!("Bottle not registered");
        }

        let count_key = (Symbol::new(&env, "evt_count"), serial);
        let count: u32 = env.storage().instance().get(&count_key).unwrap_or(0);
        let new_count = count + 1;

        let event = StorageEvent {
            cellar,
            condition,
            timestamp,
        };
        let event_key = (Symbol::new(&env, "storage_evt"), serial, count);
        env.storage().instance().set(&event_key, &event);
        env.storage().instance().set(&count_key, &new_count);

        new_count
    }

    /// Record a sale of a bottle from the current owner to a new owner
    /// (a collector). The current owner must sign. `price` is informational;
    /// no actual token transfer is performed in this MVP. Returns the new
    /// total number of transfers recorded for the bottle.
    pub fn transfer_bottle(
        env: Env,
        owner: Address,
        serial: u64,
        new_owner: Address,
        price: i128,
        timestamp: u64,
    ) -> u32 {
        // The seller must sign.
        owner.require_auth();

        if price < 0 {
            panic!("price must be non-negative");
        }

        let key = (Symbol::new(&env, "bottle"), serial);
        let mut bottle: Bottle = env
            .storage()
            .instance()
            .get(&key)
            .expect("Bottle not found");

        if bottle.flagged {
            panic!("Bottle is flagged as counterfeit");
        }
        if bottle.current_owner != owner {
            panic!("Caller is not the current owner");
        }

        bottle.current_owner = new_owner.clone();
        env.storage().instance().set(&key, &bottle);

        let xfer_count_key = (Symbol::new(&env, "xfer_count"), serial);
        let xfer_count: u32 = env.storage().instance().get(&xfer_count_key).unwrap_or(0);
        let new_xfer_count = xfer_count + 1;

        let xfer = TransferEvent {
            from: owner,
            to: new_owner,
            price,
            timestamp,
        };
        let xfer_event_key = (Symbol::new(&env, "xfer_evt"), serial, xfer_count);
        env.storage().instance().set(&xfer_event_key, &xfer);
        env.storage().instance().set(&xfer_count_key, &new_xfer_count);

        new_xfer_count
    }

    /// Verify a bottle by its serial number. Returns the total number of
    /// storage events that have been attested to for it. Returns `0` for
    /// unregistered serials. Collectors can use this to gauge provenance
    /// depth before buying.
    pub fn verify(env: Env, serial: u64) -> u32 {
        let key = (Symbol::new(&env, "bottle"), serial);
        if !env.storage().instance().has(&key) {
            return 0;
        }
        let count_key = (Symbol::new(&env, "evt_count"), serial);
        env.storage().instance().get(&count_key).unwrap_or(0)
    }

    /// Get the vintage year of a registered bottle. Panics if the serial
    /// has not been registered.
    pub fn get_vintage(env: Env, serial: u64) -> u32 {
        let key = (Symbol::new(&env, "bottle"), serial);
        let bottle: Bottle = env
            .storage()
            .instance()
            .get(&key)
            .expect("Bottle not registered");
        bottle.vintage_year
    }

    /// Check whether a bottle is currently considered authentic.
    /// Returns `false` if the serial is unknown or has been flagged as
    /// counterfeit by its original vineyard. Useful for collectors to call
    /// before completing a purchase off-chain.
    pub fn is_authentic(env: Env, serial: u64) -> bool {
        let key = (Symbol::new(&env, "bottle"), serial);
        match env.storage().instance().get::<_, Bottle>(&key) {
            Some(b) => !b.flagged,
            None => false,
        }
    }

    /// Flag a bottle as counterfeit. Only the vineyard that originally
    /// registered the bottle is allowed to call this. Once flagged, the
    /// bottle can no longer be transferred and `is_authentic` will
    /// return `false`.
    pub fn flag_counterfeit(env: Env, vineyard: Address, serial: u64) {
        vineyard.require_auth();

        let key = (Symbol::new(&env, "bottle"), serial);
        let mut bottle: Bottle = env
            .storage()
            .instance()
            .get(&key)
            .expect("Bottle not registered");
        if bottle.vineyard != vineyard {
            panic!("Only the original vineyard can flag this bottle");
        }
        bottle.flagged = true;
        env.storage().instance().set(&key, &bottle);
    }

    /// Read a single storage event back. `index` is zero-based. Returns
    /// `None` if the index is out of range. Useful for a UI that wants to
    /// show a full provenance timeline.
    pub fn get_storage_event(env: Env, serial: u64, index: u32) -> Option<StorageEvent> {
        let event_key = (Symbol::new(&env, "storage_evt"), serial, index);
        env.storage().instance().get(&event_key)
    }

    /// Read a single transfer event back. `index` is zero-based. Returns
    /// `None` if the index is out of range.
    pub fn get_transfer_event(env: Env, serial: u64, index: u32) -> Option<TransferEvent> {
        let event_key = (Symbol::new(&env, "xfer_evt"), serial, index);
        env.storage().instance().get(&event_key)
    }

    /// Convenience helper that returns the full bottle record for a serial.
    /// Returns `None` if the bottle has not been registered.
    pub fn get_bottle(env: Env, serial: u64) -> Option<Bottle> {
        let key = (Symbol::new(&env, "bottle"), serial);
        env.storage().instance().get(&key)
    }

    /// Return every serial currently registered on the contract. Helpful
    /// for off-chain indexers that want to walk the registry without
    /// guessing serials.
    pub fn list_serials(env: Env) -> Vec<u64> {
        let list_key = Symbol::new(&env, "serials");
        env.storage()
            .instance()
            .get(&list_key)
            .unwrap_or(Vec::new(&env))
    }
}

// Internal helpers — a plain `impl` block (not `#[contractimpl]`) so these
// are normal Rust methods, not contract entry points. Used to keep the
// `register_bottle` flow readable without bloating its body.
impl VintageWine {
    /// Append `serial` to the on-chain list of every serial ever registered
    /// by this contract, unless it is already present.
    fn remember_serial(env: &Env, serial: u64) {
        let list_key = Symbol::new(env, "serials");
        let mut serials: Vec<u64> = env
            .storage()
            .instance()
            .get(&list_key)
            .unwrap_or(Vec::new(env));
        if !serials.contains(serial) {
            serials.push_back(serial);
            env.storage().instance().set(&list_key, &serials);
        }
    }
}
