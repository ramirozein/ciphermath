import UIKit
import SwiftUI
import Shared
import UniformTypeIdentifiers

struct ContentView: UIViewControllerRepresentable {
    func makeCoordinator() -> Coordinator { Coordinator() }

    func makeUIViewController(context: Context) -> UIViewController {
        let files = AppleFiles(host: context.coordinator)
        let view = MainViewControllerKt.MainViewController(files: files)
        context.coordinator.view = view
        context.coordinator.files = files
        return view
    }

    func updateUIViewController(_ uiViewController: UIViewController, context: Context) {}

    final class Coordinator: NSObject, FileHost, UIDocumentPickerDelegate, UIImagePickerControllerDelegate, UINavigationControllerDelegate {
        weak var view: UIViewController?
        weak var files: AppleFiles?
        private var maximum = 0
        private var temporary: URL?

        private func failed() {
            let alert = UIAlertController(title: "Cannot access the file or camera", message: "Check file size and permissions.", preferredStyle: .alert)
            alert.addAction(UIAlertAction(title: "OK", style: .default))
            view?.present(alert, animated: true)
        }

        func pick(limit: Int32, camera: Bool) {
            maximum = Int(limit)
            if camera {
                guard UIImagePickerController.isSourceTypeAvailable(.camera) else { failed(); return }
                let picker = UIImagePickerController()
                picker.sourceType = .camera
                picker.delegate = self
                view?.present(picker, animated: true)
            } else {
                let picker = UIDocumentPickerViewController(forOpeningContentTypes: [.data])
                picker.delegate = self
                view?.present(picker, animated: true)
            }
        }

        func imagePickerController(_ picker: UIImagePickerController, didFinishPickingMediaWithInfo info: [UIImagePickerController.InfoKey: Any]) {
            picker.dismiss(animated: true) {
                guard let image = info[.originalImage] as? UIImage else { self.failed(); return }
                let scale = min(1, 1600 / max(image.size.width, image.size.height))
                let format = UIGraphicsImageRendererFormat()
                format.scale = 1
                let size = CGSize(width: image.size.width * scale, height: image.size.height * scale)
                let data = UIGraphicsImageRenderer(size: size, format: format).jpegData(withCompressionQuality: 0.94) { _ in
                    image.draw(in: CGRect(origin: .zero, size: size))
                }
                self.files?.imported(name: "camera.jpg", data: data, mime: "image/jpeg")
            }
        }

        func imagePickerControllerDidCancel(_ picker: UIImagePickerController) { picker.dismiss(animated: true) }

        func documentPicker(_ controller: UIDocumentPickerViewController, didPickDocumentsAt urls: [URL]) {
            if temporary != nil { clean(); return }
            guard let url = urls.first else { return }
            let access = url.startAccessingSecurityScopedResource()
            defer { if access { url.stopAccessingSecurityScopedResource() } }
            do {
                let details = try url.resourceValues(forKeys: [.fileSizeKey, .contentTypeKey])
                guard let size = details.fileSize, size <= maximum else { failed(); return }
                let data = try Data(contentsOf: url, options: .mappedIfSafe)
                guard data.count <= maximum else { failed(); return }
                files?.imported(name: url.lastPathComponent, data: data, mime: details.contentType?.preferredMIMEType ?? "")
            } catch { failed() }
        }

        private func clean() {
            if let folder = temporary { try? FileManager.default.removeItem(at: folder) }
            temporary = nil
        }

        func documentPickerWasCancelled(_ controller: UIDocumentPickerViewController) { clean() }

        func export(name: String, data: Data, share: Bool) {
            let folder = FileManager.default.temporaryDirectory.appendingPathComponent(UUID().uuidString)
            do {
                try FileManager.default.createDirectory(at: folder, withIntermediateDirectories: true)
                temporary = folder
                let file = folder.appendingPathComponent((name as NSString).lastPathComponent)
                try data.write(to: file, options: .completeFileProtection)
                if share {
                    let sheet = UIActivityViewController(activityItems: [file], applicationActivities: nil)
                    sheet.popoverPresentationController?.sourceView = view?.view
                    sheet.completionWithItemsHandler = { [weak self] _, _, _, _ in self?.clean() }
                    view?.present(sheet, animated: true)
                } else {
                    let picker = UIDocumentPickerViewController(forExporting: [file], asCopy: true)
                    picker.delegate = self
                    view?.present(picker, animated: true)
                }
            } catch { clean(); failed() }
        }
    }
}
