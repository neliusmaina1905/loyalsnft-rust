//
//  TokenItemModel.swift
//  LoyalsNFT
//
//  Created by Sylus Abel on 23/06/2026.
//

import Foundation

struct TokenItemModel: Codable, Identifiable {
    let id: Int
    let name: String
    let symbol: String
    let imageName: String
    let description: String
    let price: Float
    let change24h: Float
    let rank: Int
    let websiteURL: String
    let twitterURL: String
}

extension TokenItemModel {
    static var mockTokenItems: [TokenItemModel] {
        [TokenItemModel(
            id: 1,
            name: "Ethereum",
            symbol: "ETH",
            imageName: "token_eth",
            description: "Ethereum is the leading smart contract network and the main settlement layer for many EVM applications, DeFi protocols, NFTs, and tokenized assets.",
            price: 1688.26,
            change24h: 2.6,
            rank: 1,
            websiteURL: "https://ethereum.org",
            twitterURL: "https://x.com/ethereum"
        ),
        
        TokenItemModel(
            id: 2,
            name: "Tether",
            symbol: "USDT",
            imageName: "token_usdt",
            description: "Tether is one of the largest USD-pegged stablecoins, widely used for trading, payments, liquidity, and settlement across EVM networks.",
            price: 0.9988,
            change24h: 0.0,
            rank: 2,
            websiteURL: "https://tether.to",
            twitterURL: "https://x.com/Tether_to"
        ),
        
        TokenItemModel(
            id: 3,
            name: "BNB",
            symbol: "BNB",
            imageName: "token_bnb",
            description: "BNB is the native asset of the BNB Chain ecosystem, used for gas fees, staking, trading, and powering applications on BNB Smart Chain.",
            price: 580.03,
            change24h: 1.9,
            rank: 3,
            websiteURL: "https://www.bnbchain.org",
            twitterURL: "https://x.com/BNBCHAIN"
        ),
        
        TokenItemModel(
            id: 4,
            name: "USD Coin",
            symbol: "USDC",
            imageName: "token_usdc",
            description: "USDC is a regulated USD-backed stablecoin issued by Circle, commonly used for payments, DeFi, trading, treasury operations, and on-chain settlement.",
            price: 0.9996,
            change24h: 0.0,
            rank: 4,
            websiteURL: "https://www.circle.com/usdc",
            twitterURL: "https://x.com/circle"
        ),
        
        TokenItemModel(
            id: 5,
            name: "Lido Staked Ether",
            symbol: "stETH",
            imageName: "token_steth",
            description: "stETH represents ETH staked through Lido, allowing users to access staking exposure while still using the token across supported DeFi protocols.",
            price: 1687.72,
            change24h: 2.6,
            rank: 5,
            websiteURL: "https://lido.fi",
            twitterURL: "https://x.com/lidofinance"
        ),
        
        TokenItemModel(
            id: 6,
            name: "Wrapped Bitcoin",
            symbol: "WBTC",
            imageName: "token_wbtc",
            description: "WBTC is a wrapped version of Bitcoin designed for use on Ethereum and other smart contract networks, bringing BTC liquidity into DeFi.",
            price: 62617.42,
            change24h: 2.2,
            rank: 6,
            websiteURL: "https://wbtc.network",
            twitterURL: "https://x.com/WrappedBTC"
        ),
        
        TokenItemModel(
            id: 7,
            name: "Dai",
            symbol: "DAI",
            imageName: "token_dai",
            description: "Dai is a decentralized USD-pegged stablecoin originally created by MakerDAO, used widely in DeFi for lending, payments, and collateral.",
            price: 0.9995,
            change24h: 0.0,
            rank: 7,
            websiteURL: "https://makerdao.com",
            twitterURL: "https://x.com/MakerDAO"
        ),
        
        TokenItemModel(
            id: 8,
            name: "Uniswap",
            symbol: "UNI",
            imageName: "token_uni",
            description: "UNI is the governance token of Uniswap, one of the most important decentralized exchange protocols in the Ethereum and EVM ecosystem.",
            price: 2.89,
            change24h: 4.1,
            rank: 8,
            websiteURL: "https://uniswap.org",
            twitterURL: "https://x.com/Uniswap"
        ),
        
        TokenItemModel(
            id: 9,
            name: "Chainlink",
            symbol: "LINK",
            imageName: "token_link",
            description: "Chainlink is a decentralized oracle network that connects smart contracts with off-chain data, price feeds, automation, and cross-chain services.",
            price: 7.80,
            change24h: -1.8,
            rank: 9,
            websiteURL: "https://chain.link",
            twitterURL: "https://x.com/chainlink"
        ),
        
        TokenItemModel(
            id: 10,
            name: "Aave",
            symbol: "AAVE",
            imageName: "token_aave",
            description: "AAVE is the governance token of Aave, a major decentralized lending and borrowing protocol used across Ethereum and multiple EVM chains.",
            price: 71.99,
            change24h: 4.5,
            rank: 10,
            websiteURL: "https://aave.com",
            twitterURL: "https://x.com/aave"
        )]
    }
}
