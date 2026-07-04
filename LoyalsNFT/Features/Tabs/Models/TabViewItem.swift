//
//  TabViewItem.swift
//  LoyalsNFT
//
//  Created by Sylus Abel on 14/06/2026.
//

import SwiftUI

enum TabViewItem: String, CaseIterable, Identifiable {
    case home
    case explore
    case get
    case profile
    case gallery

    var id: Self { self }

    var title: String {
        switch self {
        case .home:
            return "Home"
        case .explore:
            return "Explore"
        case .get:
            return "Wallet"
        case .profile:
            return "Profile"
        case .gallery:
            return "Gallery"
        }
    }

    var systemImageName: String {
        switch self {
        case .home:
            return "house"
        case .explore:
            return "magnifyingglass.circle"
        case .get:
            return "wallet.pass"
        case .profile:
            return "person"
        case .gallery:
            return "photo.on.rectangle"
        }
    }

    var selectedSystemImageName: String {
        switch self {
        case .home:
            return "house.fill"
        case .explore:
            return "magnifyingglass.circle.fill"
        case .get:
            return "wallet.pass.fill"
        case .profile:
            return "person.fill"
        case .gallery:
            return "photo.on.rectangle.fill"
        }
    }
}
