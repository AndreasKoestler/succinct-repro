# Minitmal example of dev against local fork

## Usage

### Build

```shell
$ forge build
```

### Fork

```shell
$ anvil --fork-url https://eth.llamarpc.com
```

### Deploy

```shell
$ forge script script/FooContract.s.sol:FooContractScript --rpc-url http://localhost:8545 --private-key <pick-one> --broadast
```

Note down contract address and block number

### Generate cc sketch

```shell
$ cargo run --release -- --rpc localhost:8545 --contract <address> --block <block#>
```