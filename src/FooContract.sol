// SPDX-License-Identifier: MIT
pragma solidity ^0.8.24;

contract FooContract {
    error NotOwner();

    address public owner;

    modifier onlyOwner() {
        if (msg.sender != owner) revert NotOwner();
        _;
    }

    constructor() {
        owner = msg.sender;
    }

    function foo() external pure returns (uint256) {
        return 42;
    }
}
