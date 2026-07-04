//
//  BuyView.swift
//  LoyalsNFT
//
//  Created by Sylus Abel on 23/06/2026.
//

import SwiftUI
import SwiftfulRouting

struct BuyView: View {
    @Environment(\.router) var router
    
    @State private var isPresented: Bool = false
    
    private enum ViewableCategory {
        case tokens, collectibles
    }
    @State private var selected: ViewableCategory = .tokens
    @Namespace private var categoryIndicator
    
    let columns: [GridItem] = [
        GridItem(.flexible()),
        GridItem(.flexible())
    ]
    
    
    var body: some View {
        List {
            itemsContent
        }
        .listStyle(.plain)
        .scrollIndicators(.hidden)
        .safeAreaInset(edge: .top, spacing: 0) {
            header
        }
        .safeAreaInset(edge: .bottom) {
            Color.clear.frame(height: 0)
        }
        .sheet(isPresented: $isPresented) {
            BuyViewSheet()
                .presentationDetents([.height(490)])
                .presentationDragIndicator(.visible)
                .presentationBackground(Color(.systemBackground))
        }
    }
    
    private var itemsHeader: some View {
        HStack {
            HStack(spacing: 16) {
                categoryButton(title: "Tokens", category: .tokens)
                categoryButton(title: "Collectibles", category: .collectibles)
            }
            Spacer()
            Text(categoryBalance, format: .currency(code: "USD"))
                .font(.rubik(.subheadline))
                .contentTransition(.numericText(value: categoryBalance))
                .padding(.bottom, 12)
        }
        .padding(.top, 10)
        .padding(.bottom, 0)
    }
    
    private func categoryButton(title: String, category: ViewableCategory) -> some View {
        Button {
            withAnimation(.easeInOut(duration: 0.25)) {
                selected = category
            }
        } label: {
            VStack(spacing: 5) {
                Text(title)
                    .font(.rubik(.headline))
                    .foregroundStyle(selected == category ? Color(.accent) : .secondary)

                if selected == category {
                    Capsule()
                        .fill(Color(.accent))
                        .frame(height: 3)
                        .matchedGeometryEffect(id: "categoryIndicator", in: categoryIndicator)
                } else {
                    Color.clear
                        .frame(height: 3)
                }
            }
            .contentShape(Rectangle())
        }
        .buttonStyle(.plain)
    }

    private var header: some View {
        VStack(spacing: 8) {
            HStack {
                HStack {
                    Image(systemName: "wallet.bifold.fill")
                        .font(.title)
                    
                    Text("$44.67")
                        .font(.rubik(.title3))
                        .foregroundStyle(.foreground)
                }
                Spacer()
                HStack {
                    Button {
                        isPresented = true
                    } label: {
                        Image(systemName: "ellipsis")
                            .font(.title)
                    }
                    .foregroundStyle(.gray.opacity(0.9))
                    
                    Button {
                        router.showScreen(.push) { _ in
                            ScannerView()
                        }
                    } label: {
                        Image(systemName: "qrcode.viewfinder")
                            .font(.title)
                    }
                    .foregroundStyle(.gray.opacity(0.9))
                }
            }
            itemsHeader
                .padding(.bottom, 4)
                .listRowSeparator(.hidden)
                .listRowBackground(Color.clear)
        }
        .padding(.horizontal, Layout.screenPadding)
        .padding(.top, 8)
        .padding(.bottom, 6)
        .background(Color(.systemBackground), ignoresSafeAreaEdges: .top)
    }
    
    @ViewBuilder
    private var itemsContent: some View {
        if selected == .tokens {
            ForEach(TokenItemModel.mockTokenItems) { item in
                TokenRowItem(
                    name: item.name,
                    symbol: item.symbol,
                    imageName: item.imageName,
                    userBalance: 0.5,
                    priceUsd: item.price,
                    change24h: item.change24h
                )
                .listRowSeparator(.hidden)
                .listRowInsets(
                    EdgeInsets(
                        top: 8,
                        leading: Layout.screenPadding,
                        bottom: 8,
                        trailing: Layout.screenPadding
                    )
                )
                .swipeActions {
                    Button {
                        print("swiped")
                    } label: {
                        Label("Edit", systemImage: "pencil")
                    }
                    .tint(.accent)
                }
                .transition(
                    .asymmetric(
                        insertion: .move(edge: .leading).combined(with: .opacity),
                        removal: .move(edge: .leading).combined(with: .opacity)
                    )
                )
            }
        } else {
            ScrollView {
                LazyVGrid(columns: columns) {
                    ForEach(TopCollectionModel.mockCollections()) { item in
                        SearchedNFTItem(name: item.name, description: item.description, imageName: item.imageName) {
                            openNFT(
                                name: item.name,
                                collection: "Wallet",
                                imageName: item.imageName,
                                identifier: item.id
                            )
                        }
                    }
                }
            }
            .scrollIndicators(.hidden)
            .transition(
                .asymmetric(
                    insertion: .move(edge: .trailing).combined(with: .opacity),
                    removal: .move(edge: .trailing).combined(with: .opacity)
                )
            )
        }
    }
    
    private func openNFT(name: String, collection: String, imageName: String, identifier: String) {
        router.showScreen(.push) { _ in
            NFTDetailView(
                nft: OpenSeaNFT.mockNFT(
                    identifier: identifier,
                    name: name,
                    collection: collection,
                    imageName: imageName
                )
            )
        }
    }
    
    private var categoryBalance: Double {
        switch selected {
        case .collectibles:
            return 4.03
        case .tokens:
            return 40.64
        }
    }
}

#Preview {
    RouterView { _ in
        BuyView()
    }
}
