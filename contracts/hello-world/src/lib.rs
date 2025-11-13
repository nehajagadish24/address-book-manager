#![allow(non_snake_case)]
#![no_std]
use soroban_sdk::{contract, contracttype, contractimpl, log, Env, String, Address, Vec};

// Structure to store address book entry
#[contracttype]
#[derive(Clone)]
pub struct AddressEntry {
    pub nickname: String,
    pub stellar_address: Address,
    pub added_time: u64,
}

// Mapping owner to their address entries
#[contracttype]
pub enum AddressBook {
    Entry(Address, String), // (owner_address, nickname)
}

#[contract]
pub struct AddressBookContract;

#[contractimpl]
impl AddressBookContract {
    
    /// Add a new address to the address book
    /// owner: The owner of the address book
    /// nickname: A friendly name for the address
    /// stellar_address: The Stellar address to store
    pub fn add_address(
        env: Env, 
        owner: Address, 
        nickname: String, 
        stellar_address: Address
    ) {
        // Require authentication from the owner
        owner.require_auth();
        
        let key = AddressBook::Entry(owner.clone(), nickname.clone());
        
        // Check if nickname already exists
        let exists: bool = env.storage().persistent().has(&key);
        
        if exists {
            log!(&env, "Nickname already exists. Use update_address instead.");
            panic!("Nickname already exists!");
        }
        
        let timestamp = env.ledger().timestamp();
        
        let entry = AddressEntry {
            nickname: nickname.clone(),
            stellar_address: stellar_address.clone(),
            added_time: timestamp,
        };
        
        // Store the address entry
        env.storage().persistent().set(&key, &entry);
        env.storage().persistent().extend_ttl(&key, 5000, 5000);
        
        log!(&env, "Address added successfully with nickname: {}", nickname);
    }
    
    /// Retrieve an address by nickname
    /// owner: The owner of the address book
    /// nickname: The nickname to lookup
    pub fn get_address(env: Env, owner: Address, nickname: String) -> AddressEntry {
        let key = AddressBook::Entry(owner.clone(), nickname.clone());
        
        env.storage().persistent().get(&key).unwrap_or(AddressEntry {
            nickname: String::from_str(&env, "Not_Found"),
            stellar_address: owner.clone(), // Return owner address as default
            added_time: 0,
        })
    }
    
    /// Update an existing address entry
    /// owner: The owner of the address book
    /// nickname: The nickname to update
    /// new_address: The new Stellar address
    pub fn update_address(
        env: Env, 
        owner: Address, 
        nickname: String, 
        new_address: Address
    ) {
        // Require authentication from the owner
        owner.require_auth();
        
        let key = AddressBook::Entry(owner.clone(), nickname.clone());
        
        // Check if the entry exists
        let exists: bool = env.storage().persistent().has(&key);
        
        if !exists {
            log!(&env, "Nickname not found. Use add_address instead.");
            panic!("Nickname not found!");
        }
        
        let timestamp = env.ledger().timestamp();
        
        let entry = AddressEntry {
            nickname: nickname.clone(),
            stellar_address: new_address.clone(),
            added_time: timestamp,
        };
        
        // Update the address entry
        env.storage().persistent().set(&key, &entry);
        env.storage().persistent().extend_ttl(&key, 5000, 5000);
        
        log!(&env, "Address updated successfully for nickname: {}", nickname);
    }
    
    /// Delete an address entry
    /// owner: The owner of the address book
    /// nickname: The nickname to delete
    pub fn delete_address(env: Env, owner: Address, nickname: String) {
        // Require authentication from the owner
        owner.require_auth();
        
        let key = AddressBook::Entry(owner.clone(), nickname.clone());
        
        // Check if the entry exists
        let exists: bool = env.storage().persistent().has(&key);
        
        if !exists {
            log!(&env, "Nickname not found.");
            panic!("Nickname not found!");
        }
        
        // Remove the address entry
        env.storage().persistent().remove(&key);
        
        log!(&env, "Address deleted successfully for nickname: {}", nickname);
    }
}

#[cfg(test)]
mod test {
    use super::*;
    use soroban_sdk::testutils::{Address as _, Ledger};
    
    #[test]
    fn test_add_and_get_address() {
        let env = Env::default();
        let contract_id = env.register_contract(None, AddressBookContract);
        let client = AddressBookContractClient::new(&env, &contract_id);
        
        let owner = Address::generate(&env);
        let friend = Address::generate(&env);
        
        env.mock_all_auths();
        
        // Add address
        client.add_address(
            &owner,
            &String::from_str(&env, "Alice"),
            &friend
        );
        
        // Retrieve address
        let entry = client.get_address(&owner, &String::from_str(&env, "Alice"));
        
        assert_eq!(entry.nickname, String::from_str(&env, "Alice"));
        assert_eq!(entry.stellar_address, friend);
    }
}