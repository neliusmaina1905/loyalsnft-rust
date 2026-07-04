//
//  Typography.swift
//  Loyals
//
//  Created by Sylus Abel on 14/06/2026.
//


import SwiftUI

extension Font {
    
    static func rubikRegular(_ size: CGFloat) -> Font {
        .custom("Rubik-Regular", size: size)
    }
    
    static func rubikLight(_ size: CGFloat) -> Font {
        .custom("Rubik-Light", size: size)
    }
    
    static func rubikMedium(_ size: CGFloat) -> Font {
        .custom("Rubik-Medium", size: size)
    }
    
    static func rubikSemiBold(_ size: CGFloat) -> Font {
        .custom("Rubik-SemiBold", size: size)
    }
    
    static func rubik(_ textStyle: TextStyle) -> Font {
        switch textStyle {
        case .largeTitle:
            return .rubikSemiBold(34)
        case .title:
            return .rubikSemiBold(28)
        case .title2:
            return .rubikSemiBold(22)
        case .title3:
            return .rubikMedium(20)
        case .headline:
            return .rubikMedium(17)
        case .subheadline:
            return .rubikRegular(15)
        case .body:
            return .rubikRegular(17)
        case .callout:
            return .rubikRegular(16)
        case .footnote:
            return .rubikLight(13)
        case .caption:
            return .rubikLight(12)
        case .caption2:
            return .rubikLight(11)
        @unknown default:
            return .rubikRegular(16)
        }
    }
}
