//
//  LoyalsNFTApp.swift
//  LoyalsNFT
//
//  Created by Sylus Abel on 14/06/2026.
//

import SwiftUI
import SwiftData
import SwiftfulRouting

@main
struct LoyalsNFTApp: App {
    var sharedModelContainer: ModelContainer = {
            let schema = Schema([
                WalletAccount.self,
                NFTItem.self
            ])

            let modelConfiguration = ModelConfiguration(
                schema: schema,
                isStoredInMemoryOnly: false
            )

            do {
                return try ModelContainer(
                    for: schema,
                    configurations: [modelConfiguration]
                )
            } catch {
                fatalError("Could not create SwiftData container: \(error)")
            }
        }()
    
    var body: some Scene {
        WindowGroup {
            RouterView { _ in
                RootView()
            }
            .modelContainer(sharedModelContainer)
        }
    }
}
