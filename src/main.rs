use alloy::{
    primitives::{Address, U256},
    sol,
};
use anyhow::Result;
use clap::Parser;
use sp1_cc_host_executor::EvmSketch;
use url::Url;

sol! {
    interface FooContract {
        function foo() external pure returns (uint256);
    }
}

#[derive(Parser)]
#[command(name = "succinct-repro")]
#[command(about = "A succinct reproduction tool")]
struct Args {
    /// RPC endpoint URL
    #[arg(long)]
    rpc: Url,

    /// Block number to query
    #[arg(long)]
    block: u64,

    /// Contract address to call
    #[arg(long)]
    contract: Address,
}

#[tokio::main]
async fn main() -> Result<()> {
    let args = Args::parse();

    // Prepare the host executor.
    let sketch = EvmSketch::builder()
        .at_block(args.block)
        .el_rpc_url(args.rpc)
        .build()
        .await?;

    // Keep track of the block hash. Later, validate the client's execution against this.
    let block_hash = sketch.anchor.resolve().hash;

    // Note: You'll need to define GoblinFixture and the fooCall struct
    let foo_call = FooContract::fooCall {};

    let x: U256 = sketch
        .call(args.contract, Address::default(), foo_call)
        .await
        .map_err(anyhow::Error::msg)?
        .into();

    println!("x: {:?} bh: {:?}", x, block_hash);

    // AWK: This breaks
    //     x: 42 bh: 0xa1bb08762e38943263da9f2bb6d056883738c36652356193f664d92d65a184c5
    // Error: Trie from proof conversion error: Found mismatched staet root after reconstruction
    //  found 0x37235acab39a0a8ab30193e15c8e21e6ede756795641a7aed0708900c92c3334, expected 0x0000000000000000000000000000000000000000000000000000000000000000

    // Caused by:
    //     Found mismatched staet root after reconstruction
    //      found 0x37235acab39a0a8ab30193e15c8e21e6ede756795641a7aed0708900c92c3334, expected 0x0000000000000000000000000000000000000000000000000000000000000000
    let _input = sketch.finalize().await?;

    Ok(())
}
