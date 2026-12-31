// Reads the QR code in a screenshot and passes its text on. It won't show it, since Certum's is as good as the certificate.
//   swift scripts/release/qr.swift SCREENSHOT | gh secret set CERTUM_OTPAUTH --env windows-signing
import Foundation
import Vision

func stop(_ why: String) -> Never { FileHandle.standardError.write(Data((why + "\n").utf8)); exit(1) }
guard CommandLine.arguments.count == 2 else { stop("which picture?") }
guard isatty(1) == 0 else { stop("not shown on a screen: pipe it into gh secret set") }
let request = VNDetectBarcodesRequest()
request.symbologies = [.qr]
do { try VNImageRequestHandler(url: URL(fileURLWithPath: CommandLine.arguments[1])).perform([request]) } catch { stop("can't read the picture: \(error.localizedDescription)") }
let found = Set((request.results ?? []).compactMap(\.payloadStringValue).filter { $0.hasPrefix("otpauth://totp/") && $0.contains("secret=") })
guard found.count == 1 else { stop("\(found.count) sign-in codes in the picture; it needs exactly one") }
FileHandle.standardOutput.write(Data(found.first!.utf8))
FileHandle.standardError.write(Data("one sign-in code read\n".utf8))
