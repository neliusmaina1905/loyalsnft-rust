//
//  TopSellerView.swift
//  LoyalsNFT
//
//  Created by Sylus Abel on 01/07/2026.
//

import SwiftUI

struct TopSellerView: View {
    let seller: TopSellerModel
    
    init(seller: TopSellerModel = TopSellerModel.mockSeller) {
        self.seller = seller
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
        Image(seller.bannerImageURL)
            .resizable()
            .scaledToFill()
            .frame(height: 430)
            .frame(maxWidth: .infinity)
            .clipped()
            .overlay(alignment: .bottom) {
                LinearGradient(
                    colors: [
                        .clear,
                        Color(.systemBackground).opacity(0.18)
                    ],
                    startPoint: .top,
                    endPoint: .bottom
                )
                .frame(height: 120)
            }
    }
    
    private var detailPanel: some View {
        VStack(alignment: .leading, spacing: 22) {
            titleHeader
            projectStats
            tabs
            descriptionSection
            contractSection
            openCollectionButton
        }
        .padding(.horizontal, 24)
        .padding(.top, 28)
        .padding(.bottom, Layout.bottomPadding)
        .frame(maxWidth: .infinity, alignment: .leading)
        .background(Color(.systemBackground))
        .clipShape(RoundedRectangle(cornerRadius: 32))
    }
    
    private var titleHeader: some View {
        HStack(alignment: .top, spacing: 12) {
            VStack(alignment: .leading, spacing: 8) {
                HStack(spacing: 4) {
                    Text(seller.name)
                        .font(.rubik(.title2))
                        .fontWeight(.semibold)
                        .lineLimit(2)
                    
                    if seller.isVerified {
                        Image(systemName: "checkmark.seal.fill")
                            .font(.title3)
                            .foregroundStyle(.accent)
                    }
                }
                
                HStack(spacing: 6) {
                    Text("By")
                        .foregroundStyle(.secondary)
                    
                    Text(seller.shortOwner)
                        .fontWeight(.medium)
                    
                    Image(systemName: "checkmark.circle.fill")
                        .font(.caption)
                        .foregroundStyle(.accent)
                }
                .font(.rubik(.subheadline))
            }
            
            Spacer()
            
            Button {
                print("open project link: \(seller.projectURL)")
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
    
    private var projectStats: some View {
        HStack(spacing: 14) {
            statBadge(
                systemImage: "sparkles",
                title: "Category",
                value: seller.category
            )
            
            statBadge(
                systemImage: "cube.transparent",
                title: "Chain",
                value: seller.contracts.first?.chain.uppercased() ?? "NFT"
            )
        }
    }
    
    private var tabs: some View {
        VStack(spacing: 10) {
            HStack(spacing: 0) {
                tabTitle("Details", isSelected: true)
                tabTitle("Owners")
                tabTitle("Offers")
                tabTitle("History")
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
    
    private var descriptionSection: some View {
        VStack(alignment: .leading, spacing: 10) {
            Text("Description")
                .font(.rubik(.headline))
                .fontWeight(.medium)
            
            Text(seller.description)
                .font(.rubik(.body))
                .foregroundStyle(.secondary)
                .lineSpacing(5)
                .fixedSize(horizontal: false, vertical: true)
        }
    }
    
    private var contractSection: some View {
        VStack(alignment: .leading, spacing: 10) {
            Text("Contracts")
                .font(.rubik(.headline))
                .fontWeight(.medium)
            
            ForEach(seller.contracts) { contract in
                HStack(spacing: 10) {
                    Image(seller.imageURL)
                        .resizable()
                        .scaledToFill()
                        .frame(width: 36, height: 36)
                        .clipShape(RoundedRectangle(cornerRadius: 10))
                    
                    VStack(alignment: .leading, spacing: 2) {
                        Text(contract.chain.capitalized)
                            .font(.rubik(.subheadline))
                            .fontWeight(.medium)
                        
                        Text(contract.address.shortAddress)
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
    
    private var openCollectionButton: some View {
        Button {
            print("open opensea collection: \(seller.openseaURL)")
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
    
    private func statBadge(systemImage: String, title: String, value: String) -> some View {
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
        .frame(maxWidth: .infinity)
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
    TopSellerView()
}
