//
//  NFTDetailView.swift
//  LoyalsNFT
//
//  Created by Sylus Abel on 01/07/2026.
//

import SwiftUI

struct NFTDetailView: View {
    let nft: OpenSeaNFT
    
    init(nft: OpenSeaNFT = .mockNFT) {
        self.nft = nft
    }
    
    var body: some View {
        ScrollView(.vertical) {
            ZStack(alignment: .top) {
                heroImage
                detailPanel
                    .padding(.top, 360)
            }
        }
        .scrollIndicators(.hidden)
        .ignoresSafeArea(.container, edges: .top)
        .background(Color(.systemBackground))
    }
    
    private var heroImage: some View {
        Image(nft.displayImageName)
            .resizable()
            .scaledToFill()
            .frame(height: 430)
            .frame(maxWidth: .infinity)
            .clipped()
    }
    
    private var detailPanel: some View {
        VStack(alignment: .leading, spacing: 22) {
            header
            stats
            tabs
            description
            traits
            owners
            actionButton
        }
        .padding(.horizontal, 24)
        .padding(.top, 28)
        .padding(.bottom, Layout.bottomPadding)
        .frame(maxWidth: .infinity, alignment: .leading)
        .background(Color(.systemBackground))
        .clipShape(RoundedRectangle(cornerRadius: 32))
    }
    
    private var header: some View {
        HStack(alignment: .top, spacing: 12) {
            VStack(alignment: .leading, spacing: 8) {
                Text(nft.name)
                    .font(.rubik(.title2))
                    .fontWeight(.semibold)
                    .lineLimit(2)
                
                HStack(spacing: 6) {
                    Text(nft.collection)
                        .fontWeight(.medium)
                    Text("#\(nft.identifier)")
                        .foregroundStyle(.secondary)
                }
                .font(.rubik(.subheadline))
                
                Text("By \(nft.shortCreator)")
                    .font(.rubik(.subheadline))
                    .foregroundStyle(.secondary)
            }
            
            Spacer()
            
            Button {
                print("open nft link: \(nft.openseaURL)")
            } label: {
                Image(systemName: "link")
                    .font(.title3)
                    .frame(width: 50, height: 50)
                    .background(.foreground.opacity(0.06))
                    .clipShape(Circle())
            }
            .buttonStyle(.plain)
        }
    }
    
    private var stats: some View {
        HStack(spacing: 14) {
            statBadge(title: "Value", value: nft.displayValueUSD, systemImage: "tag")
            statBadge(title: "Rarity", value: "#\(nft.rarity.rank)", systemImage: "sparkles")
        }
    }
    
    private var tabs: some View {
        VStack(spacing: 10) {
            HStack(spacing: 0) {
                tabTitle("Details", isSelected: true)
                tabTitle("Owners")
                tabTitle("Traits")
                tabTitle("Agent")
            }
            Rectangle()
                .fill(.secondary.opacity(0.18))
                .frame(height: 1)
                .overlay(alignment: .leading) {
                    Rectangle()
                        .fill(.primary)
                        .frame(width: 86, height: 1)
                }
        }
    }
    
    private var description: some View {
        VStack(alignment: .leading, spacing: 10) {
            Text("Description")
                .font(.rubik(.headline))
                .fontWeight(.medium)
            Text(nft.description)
                .font(.rubik(.body))
                .foregroundStyle(.secondary)
                .lineSpacing(5)
        }
    }
    
    private var traits: some View {
        VStack(alignment: .leading, spacing: 10) {
            Text("Traits")
                .font(.rubik(.headline))
                .fontWeight(.medium)
            LazyVGrid(columns: [GridItem(.flexible()), GridItem(.flexible())], spacing: 10) {
                ForEach(nft.traits) { trait in
                    VStack(alignment: .leading, spacing: 4) {
                        Text(trait.traitType)
                            .font(.rubik(.caption))
                            .foregroundStyle(.secondary)
                        Text(trait.maxValue)
                            .font(.rubik(.subheadline))
                            .fontWeight(.medium)
                            .lineLimit(1)
                    }
                    .padding(12)
                    .frame(maxWidth: .infinity, alignment: .leading)
                    .background(.foreground.opacity(0.055))
                    .clipShape(RoundedRectangle(cornerRadius: 16))
                }
            }
        }
    }
    
    private var owners: some View {
        VStack(alignment: .leading, spacing: 10) {
            Text("Owners")
                .font(.rubik(.headline))
                .fontWeight(.medium)
            ForEach(nft.owners) { owner in
                HStack(spacing: 10) {
                    Image("AppLogo")
                        .resizable()
                        .scaledToFill()
                        .frame(width: 36, height: 36)
                        .clipShape(Circle())
                    VStack(alignment: .leading, spacing: 2) {
                        Text(owner.shortAddress)
                            .font(.rubik(.subheadline))
                            .fontWeight(.medium)
                        Text("Quantity: \(owner.quantityString)")
                            .font(.rubik(.caption))
                            .foregroundStyle(.secondary)
                    }
                    Spacer()
                }
                .padding(12)
                .background(.foreground.opacity(0.055))
                .clipShape(RoundedRectangle(cornerRadius: 16))
            }
        }
    }
    
    private var actionButton: some View {
        Button {
            print("open nft: \(nft.openseaURL)")
        } label: {
            Text("View NFT")
                .font(.rubik(.headline))
                .fontWeight(.medium)
                .frame(maxWidth: .infinity)
                .frame(height: 56)
                .foregroundStyle(Color(.systemBackground))
                .background(Color.primary)
                .clipShape(RoundedRectangle(cornerRadius: 18))
        }
        .buttonStyle(.plain)
    }
    
    private func statBadge(title: String, value: String, systemImage: String) -> some View {
        HStack(spacing: 10) {
            Image(systemName: systemImage)
                .font(.title3)
                .frame(width: 44, height: 44)
                .background(.foreground.opacity(0.055))
                .clipShape(Circle())
            VStack(alignment: .leading, spacing: 2) {
                Text(title)
                    .font(.rubik(.caption))
                    .foregroundStyle(.secondary)
                Text(value)
                    .font(.rubik(.headline))
                    .fontWeight(.medium)
                    .lineLimit(1)
                    .minimumScaleFactor(0.8)
            }
            Spacer(minLength: 0)
        }
    }
    
    private func tabTitle(_ title: String, isSelected: Bool = false) -> some View {
        Text(title)
            .font(.rubik(.subheadline))
            .fontWeight(isSelected ? .medium : .regular)
            .foregroundStyle(isSelected ? .primary : .secondary)
            .frame(maxWidth: .infinity)
    }
}

#Preview {
    NFTDetailView()
}
