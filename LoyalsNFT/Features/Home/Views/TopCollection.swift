//
//  TopCollection.swift
//  LoyalsNFT
//
//  Created by Sylus Abel on 16/06/2026.
//

import SwiftUI

struct TopCollection: View {
    var name: String = "Luntasaz"
    var itemIndex: Int = 1
    var imageName: String = "icon"
    var currency: String = "ETH"
    var description: String = "0xfc4...9bf"
    var price: Float = 44.87
    var isSaved: Bool = true
    var onClickCollection: (() -> Void)?
    
    var body: some View {
        HStack {
            Text("\(itemIndex).")
                .font(.rubik(.headline))
                .padding(.trailing, 2)
            
            HStack {
                Image(imageName)
                    .resizable()
                    .frame(width: 40, height: 40)
                    .scaledToFill()
                    .clipShape(Circle())
                VStack(alignment: .leading) {
                    Text(name)
                        .font(.rubik(.body))
                    Text("\(price, specifier: "%.2f") \(currency)")
                        .font(.rubik(.subheadline))
                        .foregroundStyle(.gray.opacity(0.9))
                }
            }
            Spacer()
            Button {
                print("bookmarking")
            } label: {
                Text("\(isSaved ? "Following" : "Follow")")
                    .font(.rubik(.callout))
            }
            .padding(.horizontal)
            .frame(height: 34)
            .foregroundStyle(isSaved ? Color(.secondaryLabel) : Color(.systemBackground))
            .background(isSaved ? Color(.tertiarySystemFill) : Color.primary)
            .clipShape(RoundedRectangle(cornerRadius: 16))

        }
        .padding(.horizontal, 2)
        .contentShape(Rectangle())
        .onTapGesture {
            onClickCollection?()
        }
    }
}

#Preview {
    TopCollection()
}
