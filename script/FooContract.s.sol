// SPDX-License-Identifier: UNLICENSED
pragma solidity ^0.8.13;

import {Script} from "forge-std/Script.sol";
import {FooContract} from "../src/FooContract.sol";

contract FooContractScript is Script {
    FooContract public fixture;

    function setUp() public {}

    function run() public {
        vm.startBroadcast();

        fixture = new FooContract();

        vm.stopBroadcast();
    }
}
