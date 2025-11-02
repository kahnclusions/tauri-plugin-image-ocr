import SwiftRs
import Tauri
import UIKit
import WebKit
import Foundation
import Vision
import ImageIO
import OSLog

class RecognizeArgs: Decodable {
  let bytes: [UInt8]
  let languages: [String]?
  let orientation: UInt32?
}

fileprivate struct Point: Codable { let x: Double; let y: Double }
fileprivate struct Item:  Codable { let text: String; let topLeft: Point; let topRight: Point; let bottomRight: Point; let bottomLeft: Point; }

fileprivate func toPoint(_ p: CGPoint) -> Point {
    Point(x: Double(p.x), y: Double(p.y))
}

extension CGImagePropertyOrientation {
    init(_ ui: UIImage.Orientation) {
        switch ui {
        case .up:            self = .up
        case .down:          self = .down
        case .left:          self = .left
        case .right:         self = .right
        case .upMirrored:    self = .upMirrored
        case .downMirrored:  self = .downMirrored
        case .leftMirrored:  self = .leftMirrored
        case .rightMirrored: self = .rightMirrored
        @unknown default:    self = .up
        }
    }
}

fileprivate func runOCR(
  uiImage: UIImage,
  cgImage: CGImage,
  languages: [String]?,
  orientation: CGImagePropertyOrientation
) throws -> [Item] {
  let size = uiImage.size
  let log = Logger(subsystem: "dev.ck.jizhu", category: "ImageOcrPlugin")
    
    log.info("Got image \(size.width)px x \(size.height)px in \(orientation.rawValue)")

  var items: [Item] = []

  let req = VNRecognizeTextRequest { req, _ in
    guard let obs = req.results as? [VNRecognizedTextObservation] else { return }
    items.reserveCapacity(obs.count)

    for o in obs {
      guard let best = o.topCandidates(1).first else { continue }
      let range = best.string.startIndex..<best.string.endIndex
      if let q = try? best.boundingBox(for: range) {
          items.append(Item(text: best.string, topLeft: toPoint(q.topLeft), topRight: toPoint(q.topRight), bottomRight: toPoint(q.bottomRight), bottomLeft: toPoint(q.bottomLeft) ))
      }
    }
  }
  req.recognitionLevel = .accurate
  if let langs = languages, !langs.isEmpty {
    // BCP-47 codes, ["zh-Hans", "ja-JP", "en-US"], try to put the most complex one first.
    req.recognitionLanguages = langs
  }
  // req.usesLanguageCorrection = true

  let handler = VNImageRequestHandler(cgImage: cgImage, orientation: orientation, options: [:])
  try handler.perform([req])
  return items
}


class ImageOcrPlugin: Plugin {
@objc public func recognize(_ invoke: Invoke) {
    do {
      let args = try invoke.parseArgs(RecognizeArgs.self)
      let data = Data(args.bytes)
      guard let uiImage = UIImage(data: data),
      let cgImage = uiImage.cgImage else {
        invoke.reject("Invalid image data")
        return
      }
        
      let exif = CGImagePropertyOrientation(uiImage.imageOrientation)
        let oriRaw = args.orientation ?? CGImagePropertyOrientation(uiImage.imageOrientation).rawValue
        let orientation = CGImagePropertyOrientation(rawValue: oriRaw) ?? .up

        let items = try runOCR(uiImage: uiImage, cgImage: cgImage, languages: args.languages, orientation: orientation)
      invoke.resolve(items)
    } catch {
      invoke.reject("Invalid args or Vision error: \(error.localizedDescription)")
    }
  }
}

@_cdecl("init_plugin_image_ocr")
func initPlugin() -> Plugin {
  return ImageOcrPlugin()
}
