//
//  LottieAnimation.swift
//  LoyalsNFT
//
//  Created by Sylus Abel on 14/06/2026.
//

import SwiftUI
import DotLottie

struct LottieAnimation: View {
    var fileName: String = "LoyalsWelcome"
    var autoPlay: Bool = true
    var loopCount: Int? = 0
    var loop: Bool = true
    
    var body: some View {
        DotLottieAnimation(fileName: self.fileName, config: AnimationConfig(autoplay: self.autoPlay, loop: self.loop, loopCount: self.loopCount)).view()
    }
}

#Preview {
    LottieAnimation(fileName: "LoyalsWelcome", autoPlay: true, loop: true)
    
    LottieAnimation(fileName: "NoNFTs", autoPlay: true, loop: true)
}
