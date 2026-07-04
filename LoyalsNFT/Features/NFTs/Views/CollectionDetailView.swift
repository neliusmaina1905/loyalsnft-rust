//
//  CollectionDetailView.swift
//  LoyalsNFT
//
//  Created by Sylus Abel on 01/07/2026.
//

import SwiftUI

struct CollectionDetailView: View {
    let collection: OpenSeaCollection
    
    init(collection: OpenSeaCollection = .mockCollection) {
        self.collection = collection
    }
    
    var body: some View {
        ScrollView(.vertical) {
            ZStack(alignment: .top) {
                heroImage
                detailPanel
                    .padding(.top, 350)
            }
        }
        .scrollIndicators(.hidden)
        .ignoresSafeArea(.container, edges: .top)
        .background(Color(.systemBackground))
    }
    
    private var heroImage: some View {
        Image(collection.bannerImageURL)
            .resizable()
            .scaledToFill()
            .frame(height: 420)
            .frame(maxWidth: .infinity)
            .clipped()
    }
    
    private var detailPanel: some View {
        VStack(alignment: .leading, spacing: 22) {
            header
            stats
            tabs
            description
            contracts
            socialLinks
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
            Image(collection.imageURL)
                .resizable()
                .scaledToFill()
                .frame(width: 64, height: 64)
                .clipShape(RoundedRectangle(cornerRadius: 16))
            
            VStack(alignment: .leading, spacing: 6) {
                HStack(spacing: 4) {
                    Text(collection.name)
                        .font(.rubik(.title2))
                        .fontWeight(.semibold)
                        .lineLimit(2)
                    
                    if collection.isVerified {
                        Image(systemName: "checkmark.seal.fill")
                            .font(.title3)
                            .foregroundStyle(.accent)
                    }
                }
                
                Text("By \(collection.shortOwner)")
                    .font(.rubik(.subheadline))
                    .foregroundStyle(.secondary)
            }
            
            Spacer()
        }
    }
    
    private var stats: some View {
        HStack(spacing: 14) {
            statBadge(title: "Items", value: collection.displaySupply, systemImage: "square.grid.2x2")
            statBadge(title: "Owners", value: collection.uniqueItemCount.formatted(), systemImage: "person.2")
        }
    }
    
    private var tabs: some View {
        VStack(spacing: 10) {
            HStack(spacing: 0) {
                tabTitle("Details", isSelected: true)
                tabTitle("Items")
                tabTitle("Fees")
                tabTitle("Rarity")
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
            Text(collection.description)
                .font(.rubik(.body))
                .foregroundStyle(.secondary)
                .lineSpacing(5)
        }
    }
    
    private var contracts: some View {
        VStack(alignment: .leading, spacing: 10) {
            Text("Contracts")
                .font(.rubik(.headline))
                .fontWeight(.medium)
            ForEach(collection.contracts) { contract in
                infoRow(
                    imageName: collection.imageURL,
                    title: contract.chain.capitalized,
                    subtitle: contract.address.shortAddress
                )
            }
        }
    }
    
    private var socialLinks: some View {
        HStack(spacing: 10) {
            linkPill("OpenSea")
            if !collection.twitterUsername.isEmpty {
                linkPill("@\(collection.twitterUsername)")
            }
            if !collection.discordURL.isEmpty {
                linkPill("Discord")
            }
        }
    }
    
    private var actionButton: some View {
        Button {
            print("open collection: \(collection.openseaURL)")
        } label: {
            Text("View Collection")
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
            }
            Spacer(minLength: 0)
        }
    }
    
    private func infoRow(imageName: String, title: String, subtitle: String) -> some View {
        HStack(spacing: 10) {
            Image(imageName)
                .resizable()
                .scaledToFill()
                .frame(width: 36, height: 36)
                .clipShape(RoundedRectangle(cornerRadius: 10))
            VStack(alignment: .leading, spacing: 2) {
                Text(title)
                    .font(.rubik(.subheadline))
                    .fontWeight(.medium)
                Text(subtitle)
                    .font(.rubik(.caption))
                    .foregroundStyle(.secondary)
            }
            Spacer()
        }
        .padding(12)
        .background(.foreground.opacity(0.055))
        .clipShape(RoundedRectangle(cornerRadius: 16))
    }
    
    private func linkPill(_ title: String) -> some View {
        Text(title)
            .font(.rubik(.caption))
            .foregroundStyle(.secondary)
            .lineLimit(1)
            .padding(.horizontal, 10)
            .padding(.vertical, 8)
            .background(.foreground.opacity(0.07))
            .clipShape(Capsule())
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
    CollectionDetailView()
}
