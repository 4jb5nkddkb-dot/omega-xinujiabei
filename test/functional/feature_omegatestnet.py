#!/usr/bin/env python3
# Copyright (c) 2026-present The Bitcoin Core developers
# Distributed under the MIT software license, see the accompanying
# file COPYING or http://www.opensource.org/licenses/mit-license.php.
"""Smoke test for Omega's isolated, manually peered development test network."""

from test_framework.test_framework import BitcoinTestFramework
from test_framework.util import assert_equal


class OmegaTestNetTest(BitcoinTestFramework):
    def set_test_params(self):
        self.num_nodes = 2
        self.chain = "omegatestnet"
        self.setup_clean_chain = True
        self.uses_wallet = False

    def run_test(self):
        for node in self.nodes:
            info = node.getblockchaininfo()
            assert_equal(info["chain"], "omegatestnet")
            assert_equal(info["blocks"], 0)
            assert_equal(
                node.getblockhash(0),
                "00000016f35f684fdb111376675e9d026f80c681536f1472508663bc6f141f8f",
            )
            assert_equal(len(node.getpeerinfo()), 1)

            pubkey = "0279be667ef9dcbbac55a06295ce870b07029bfcdb2dce28d959f2815b16f81798"
            bech32_descriptor = node.getdescriptorinfo(f"wpkh({pubkey})")["descriptor"]
            legacy_descriptor = node.getdescriptorinfo(f"pkh({pubkey})")["descriptor"]
            assert_equal(node.deriveaddresses(bech32_descriptor)[0][:3], "ot1")
            assert_equal(node.deriveaddresses(legacy_descriptor)[0][:2], "WZ")


if __name__ == "__main__":
    OmegaTestNetTest(__file__).main()
