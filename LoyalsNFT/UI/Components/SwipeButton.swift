//
//  SwipeButton.swift
//  LoyalsNFT
//
//  Created by Sylus Abel on 14/06/2026.
//

import SwiftUI
import UIKit

struct SwipeToStartButton: View {
    var title: String = "Swipe to get started"
    var completedTitle: String = "Opening gallery"
    var iconName: String = "chevron.right.2"
    var completedIconName: String = "checkmark"
    var height: CGFloat = 72
    var knobSize: CGFloat = 58
    var horizontalPadding: CGFloat = 7
    var thresholdRatio: CGFloat = 0.72
    var foregroundColor: Color = .primary
    var backgroundColor: Color = Color(.secondarySystemBackground)
    var progressColor: Color = Color(.tertiarySystemFill)
    var knobColor: Color = Color(.systemBackground)
    var accentColor: Color = Color(red: 0.78, green: 1.0, blue: 0.0)
    var resetsAfterCompletion: Bool = false
    var onComplete: () -> Void

    @State private var dragOffset: CGFloat = 0
    @State private var isIndicatorPulsing = false
    @State private var hasCrossedThreshold = false
    @State private var isCompleted = false

    private var trackCornerRadius: CGFloat { height / 2 }
    private var knobIconName: String { isCompleted ? completedIconName : iconName }
    private var labelText: String { isCompleted ? completedTitle : title }
    private var progressHeight: CGFloat { max(0, height - horizontalPadding * 2) }

    var body: some View {
        GeometryReader { geometry in
            let metrics = SwipeMetrics(
                width: geometry.size.width,
                knobSize: knobSize,
                horizontalPadding: horizontalPadding,
                thresholdRatio: thresholdRatio,
                dragOffset: dragOffset
            )

            ZStack(alignment: .leading) {
                track
                progressFill(width: metrics.progressWidth)
                label(progress: metrics.progress)
                knob(maxOffset: metrics.maxOffset, threshold: metrics.threshold)
            }
            .onAppear {
                isIndicatorPulsing = true
            }
        }
        .frame(height: height)
    }

    private var track: some View {
        Capsule()
            .fill(backgroundColor)
            .overlay {
                Capsule()
                    .stroke(.primary.opacity(0.10), lineWidth: 1)
            }
            .shadow(color: .black.opacity(0.12), radius: 16, x: 0, y: 8)
    }

    private func progressFill(width: CGFloat) -> some View {
        Capsule()
            .fill(progressColor)
            .frame(width: width, height: progressHeight)
            .padding(.leading, horizontalPadding)
            .opacity(isCompleted ? 1 : 0.92)
    }

    private func label(progress: CGFloat) -> some View {
        let opacity = isCompleted ? 1 : max(0, 1 - progress * 2.4)

        return HStack(spacing: 8) {
            Spacer(minLength: 0)

            Text(labelText)
                .font(.rubikSemiBold(17))
                .foregroundStyle(foregroundColor)
                .lineLimit(1)
                .minimumScaleFactor(0.8)
                .opacity(opacity)

            Image(systemName: iconName)
                .font(.system(size: 15, weight: .bold))
                .foregroundStyle(.accent)
                .offset(x: isIndicatorPulsing ? 5 : 0)
                .opacity(isCompleted ? 0 : min(opacity, isIndicatorPulsing ? 1 : 0.45))

            Spacer(minLength: 0)
        }
        .padding(.leading, knobSize + 10)
        .padding(.trailing, 14)
        .animation(.easeInOut(duration: 0.7).repeatForever(autoreverses: true), value: isIndicatorPulsing)
    }

    private func knob(maxOffset: CGFloat, threshold: CGFloat) -> some View {
        Circle()
            .fill(knobColor)
            .frame(width: knobSize, height: knobSize)
            .overlay {
                Circle()
                    .stroke(.primary.opacity(0.12), lineWidth: 1)
            }
            .overlay {
                Image(systemName: knobIconName)
                    .font(.system(size: 18, weight: .black))
                    .foregroundStyle(foregroundColor)
            }
            .shadow(color: .black.opacity(0.16), radius: 10, x: 0, y: 4)
            .offset(x: horizontalPadding + dragOffset)
            .gesture(dragGesture(maxOffset: maxOffset, threshold: threshold))
            .accessibilityLabel(title)
            .accessibilityHint("Drag right to complete")
    }

    private func dragGesture(maxOffset: CGFloat, threshold: CGFloat) -> some Gesture {
        DragGesture(minimumDistance: 0)
            .onChanged { value in
                guard !isCompleted else { return }
                updateDrag(value.translation.width, maxOffset: maxOffset, threshold: threshold)
            }
            .onEnded { _ in
                guard !isCompleted else { return }
                finishDrag(maxOffset: maxOffset, threshold: threshold)
            }
    }

    private func updateDrag(_ translationWidth: CGFloat, maxOffset: CGFloat, threshold: CGFloat) {
        let translation = max(0, min(translationWidth, maxOffset))
        dragOffset = translation

        if translation > threshold && !hasCrossedThreshold {
            hasCrossedThreshold = true
            lightHaptic()
        }

        if translation < threshold {
            hasCrossedThreshold = false
        }
    }

    private func finishDrag(maxOffset: CGFloat, threshold: CGFloat) {
        if dragOffset > threshold {
            completeSwipe(maxOffset: maxOffset)
        } else {
            resetSwipe()
        }
    }

    private func completeSwipe(maxOffset: CGFloat) {
        isCompleted = true

        withAnimation(.easeOut(duration: 0.12)) {
            dragOffset = maxOffset
        }

        successHaptic()
        onComplete()

        if resetsAfterCompletion {
            DispatchQueue.main.asyncAfter(deadline: .now() + 0.65) {
                isCompleted = false
                resetSwipe()
            }
        }
    }

    private func resetSwipe() {
        hasCrossedThreshold = false

        withAnimation(.spring(response: 0.45, dampingFraction: 0.72)) {
            dragOffset = 0
        }
    }

    private func lightHaptic() {
        let generator = UIImpactFeedbackGenerator(style: .light)
        generator.prepare()
        generator.impactOccurred()
    }

    private func successHaptic() {
        let generator = UINotificationFeedbackGenerator()
        generator.prepare()
        generator.notificationOccurred(.success)
    }
}

private struct SwipeMetrics {
    let width: CGFloat
    let knobSize: CGFloat
    let horizontalPadding: CGFloat
    let thresholdRatio: CGFloat
    let dragOffset: CGFloat

    var maxOffset: CGFloat {
        max(0, width - knobSize - horizontalPadding * 2)
    }

    var progress: CGFloat {
        guard maxOffset > 0 else { return 0 }
        return min(dragOffset / maxOffset, 1)
    }

    var progressWidth: CGFloat {
        max(knobSize, knobSize + dragOffset)
    }

    var threshold: CGFloat {
        maxOffset * thresholdRatio
    }
}

#Preview {
    VStack(spacing: 24) {
        SwipeToStartButton {
            print("on complete triggered")
        }

        SwipeToStartButton(
            title: "Bid",
            completedTitle: "Bidding",
            iconName: "cart.fill",
            height: 58,
            knobSize: 46,
            resetsAfterCompletion: true
        ) {
            print("bid triggered")
        }
        .frame(width: 220)
    }
    .padding()
}
