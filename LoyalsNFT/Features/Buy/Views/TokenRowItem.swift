//
//  TokenRowItem.swift
//  LoyalsNFT
//
//  Created by Sylus Abel on 23/06/2026.
//

import SwiftUI

struct TokenRowItem: View {
    var name: String = "Avalanche"
    var symbol: String = "AVAX"
    var imageName: String = "avax"
    var userBalance: Float = 200
    var priceUsd: Float = 12.77
    var change24h: Float = -1.45
    
    
    var body: some View {
        HStack {
            HStack {
                Image(imageName)
                    .resizable()
                    .frame(width: 50, height: 50)
                VStack(alignment: .leading, spacing: 4) {
                    Text(name)
                        .font(.rubik(.headline))
                    
                    Text("\(userBalance, specifier: "%.3f") \(symbol)")
                        .font(.rubik(.subheadline))
                        .foregroundStyle(.gray.opacity(0.9))
                        .bold()
                }
            }
            Spacer()
            VStack(alignment: .trailing, spacing: 4) {
                Text("$\((userBalance * priceUsd), specifier: "%.2f")")
                    .font(.rubik(.subheadline))
                
                Text("\(change24h, specifier: "%.2f")%")
                    .font(.rubik(.footnote))
                    .foregroundStyle(change24h > 0 ? .green : .red)
            }
        }
    }
}

#Preview {
    TokenRowItem()
        .padding(.horizontal, Layout.screenPadding)
}
