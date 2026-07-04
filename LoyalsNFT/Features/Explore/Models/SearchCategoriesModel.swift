//
//  SearchCategoriesModel.swift
//  LoyalsNFT
//
//  Created by Sylus Abel on 21/06/2026.
//

import Foundation

enum SearchCategory: String, CaseIterable, Identifiable {
    var id: String {
        self.rawValue
    }
    
    case all
    case art
    case gaming
    case photography
    case profiles
    
    
}
