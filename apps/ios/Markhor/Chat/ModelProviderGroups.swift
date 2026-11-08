import Foundation

struct ModelGroup {
    let title: String?
    let models: [ModelOption]
}

enum ModelProviderGroups {
    /* "anthropic/opus" names its provider; plain ids do not */
    static func provider(of id: String) -> String? {
        guard let slash = id.firstIndex(of: "/"), slash != id.startIndex else {
            return nil
        }

        return String(id[..<slash])
    }

    /* one provider or none: a single untitled group */
    static func groups(_ models: [ModelOption]) -> [ModelGroup] {
        let providers = models.map { provider(of: $0.id) }

        guard Set(providers.compactMap { $0 }).count > 1 else {
            return [ModelGroup(title: nil, models: models)]
        }

        var order: [String?] = []

        providers.forEach { if !order.contains($0) { order.append($0) } }

        return order.map { key in
            ModelGroup(title: key?.capitalized, models: models.filter { provider(of: $0.id) == key })
        }
    }
}
