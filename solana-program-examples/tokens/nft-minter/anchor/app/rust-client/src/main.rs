use anchor_client::{
    solana_client::rpc_client::RpcClient,
    solana_sdk::{
        commitment_config::CommitmentConfig,
        native_token::LAMPORTS_PER_SOL,
        signature::Keypair,
        signer::Signer,
        // system_program,
    },
    Client, Cluster,
};
use anchor_lang::prelude::*;
use solana_system_interface::program as system_program;
use std::rc::Rc;

// declare_program!(nft_minter)
declare_program!(nft_minter);
use nft_minter::{client::accounts, client::args, };

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let connection =
        RpcClient::new_with_commitment("https://127.0.0.1:8899", CommitmentConfig::confirmed());

    let payer = Keypair::new();
    let mint_account = Keypair::new();
    println!("Generated Keypairs:");
    println!("   Payer: {}", payer.pubkey());
    println!("   Mint: {}", mint_account.pubkey());

    println!("\nRequesting 1 SOL airdrop to payer");
    let airdrop_signature = connection.request_airdrop(&payer.pubkey(), LAMPORTS_PER_SOL)?;

    while !connection.confirm_transaction(&airdrop_signature)? {
        println!("Awaiting confirmation for airdrop...");
        std::thread::sleep(std::time::Duration::from_millis(100));
    }
    println!("   Airdrop confirmed!");

    // Create program client
    let provider = Client::new_with_options(
        Cluster::Localnet,
        Rc::new(payer),
        CommitmentConfig::confirmed(),
    );
    let program = provider.program(nft_minter::ID);

    // Build and send the transaction
    println!("\nSending transaction to mint NFT...");
    let tx = program
        .request()
        .accounts(accounts::MintNft {
            payer: program.payer(),
            mint_account: mint_account.pubkey(),
            
            // metadata_account,
            // edition_account,
            // associated_token_account,
            // token_program,
            // token_metadata_program,
            // associated_token_program,
            // system_program,
            // rent
        });


    Ok(())
}
