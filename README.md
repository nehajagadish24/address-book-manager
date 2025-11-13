# Address Book Manager

## Project Title
**Address Book Manager - Decentralized Contact Management on Stellar**

## Project Description
The Address Book Manager is a decentralized smart contract built on the Stellar blockchain using Soroban SDK. It allows users to create and manage an encrypted address book for storing frequently used Stellar addresses with friendly nicknames. This eliminates the need to remember long cryptographic addresses and provides a secure, blockchain-based solution for contact management.

Users can add, retrieve, update, and delete address entries, with each entry containing a nickname, Stellar address, and timestamp. The contract ensures that only the owner can modify their address book through authentication mechanisms.

## Project Vision
Our vision is to simplify blockchain interactions by providing a user-friendly way to manage Stellar addresses. We aim to:

- **Enhance User Experience**: Replace complex cryptographic addresses with memorable nicknames
- **Ensure Security**: Leverage blockchain's immutability and authentication to protect user data
- **Promote Adoption**: Lower the barrier to entry for blockchain users by simplifying address management
- **Build Trust**: Create a transparent, decentralized solution without relying on centralized databases
- **Enable Interoperability**: Provide a foundation for other dApps to integrate address book functionality

## Key Features

### 1. **Add Address**
- Store Stellar addresses with custom nicknames
- Automatic timestamp recording for each entry
- Duplicate nickname prevention
- Owner authentication required

### 2. **Get Address**
- Retrieve stored addresses by nickname
- Fast lookup mechanism
- Returns complete entry details including timestamp
- Graceful handling of non-existent entries

### 3. **Update Address**
- Modify existing address entries
- Maintains nickname while updating address
- Updates timestamp automatically
- Requires owner authentication

### 4. **Delete Address**
- Remove unwanted entries from address book
- Permanent deletion from persistent storage
- Owner authentication required
- Error handling for non-existent entries

### 5. **Security Features**
- Owner-only access control
- Blockchain-based authentication
- Persistent storage with extended TTL
- Protection against unauthorized modifications

### 6. **Data Persistence**
- 5000-ledger TTL (Time To Live)
- Automatic TTL extension on operations
- Persistent storage for reliability
- Efficient key-value mapping

## Future Scope

### Short-term Enhancements
1. **Bulk Operations**: Add support for importing/exporting multiple addresses
2. **Search Functionality**: Implement partial nickname search and filtering
3. **Categories**: Allow users to organize addresses into categories (friends, business, exchanges)
4. **Address Validation**: Add additional validation for Stellar address formats

### Medium-term Developments
1. **Shared Address Books**: Enable sharing of specific entries with other users
2. **Address Labels**: Support multiple labels per address for better organization
3. **Transaction History**: Track interactions with saved addresses
4. **Notes Field**: Add optional notes or descriptions for each address entry

### Long-term Vision
1. **Cross-Chain Support**: Extend to other blockchain networks beyond Stellar
2. **ENS-like Integration**: Implement human-readable names that resolve to addresses
3. **Mobile Integration**: Develop mobile apps with QR code scanning
4. **Social Features**: Allow users to request address exchanges securely
5. **Analytics Dashboard**: Provide insights on frequently used addresses
6. **Backup & Recovery**: Implement secure backup mechanisms
7. **Multi-signature Support**: Add support for multi-sig address management
8. **Integration APIs**: Provide APIs for wallet and dApp integration

### Advanced Features
- **Encryption Layers**: Add optional client-side encryption for sensitive data
- **Reputation System**: Implement address reputation tracking
- **Smart Recommendations**: Suggest addresses based on transaction patterns
- **Decentralized Identity**: Integration with DID (Decentralized Identity) standards

---

## Technical Details

### Technology Stack
- **Blockchain**: Stellar Network
- **Smart Contract Framework**: Soroban SDK
- **Language**: Rust
- **Storage**: Persistent on-chain storage

### Contract Functions
```rust
add_address(owner, nickname, stellar_address)
get_address(owner, nickname) -> AddressEntry
update_address(owner, nickname, new_address)
delete_address(owner, nickname)
```

### Data Structure
```rust
AddressEntry {
    nickname: String,
    stellar_address: Address,
    added_time: u64,
}
```

---

## Getting Started

### Prerequisites
- Rust toolchain
- Soroban CLI
- Stellar account

### Installation
```bash
# Clone the repository
git clone <repository-url>

# Build the contract
soroban contract build

# Deploy to Stellar testnet
soroban contract deploy \
  --wasm target/wasm32-unknown-unknown/release/address_book.wasm \
  --network testnet
```

### Usage Example
```bash
# Add an address
soroban contract invoke \
  --id <CONTRACT_ID> \
  --network testnet \
  -- add_address \
  --owner <YOUR_ADDRESS> \
  --nickname "Alice" \
  --stellar_address <ALICE_ADDRESS>

# Retrieve an address
soroban contract invoke \
  --id <CONTRACT_ID> \
  --network testnet \
  -- get_address \
  --owner <YOUR_ADDRESS> \
  --nickname "Alice"
```

---

## Contributing
We welcome contributions! Please see our contributing guidelines for more details.

## License
This project is licensed under the MIT License.

## Contact
For questions or support, please open an issue on GitHub.

---

**Built with ❤️ for the Stellar Community**