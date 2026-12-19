import Foundation

public struct WebUpdateNetwork: UpdateNetwork {
    private static let okStatus = 200

    public init() {}

    public func text(from url: URL) async throws -> String {
        let (data, response) = try await URLSession.shared.data(from: url)
        try Self.requireOk(response)
        return String(decoding: data, as: UTF8.self)
    }

    public func file(from url: URL) async throws -> URL {
        let (file, response) = try await URLSession.shared.download(from: url)
        try Self.requireOk(response)
        return file
    }

    private static func requireOk(_ response: URLResponse) throws {
        let status = (response as? HTTPURLResponse)?.statusCode ?? 0
        guard status == okStatus else {
            throw UpdateFailure.badStatus(status)
        }
    }
}
