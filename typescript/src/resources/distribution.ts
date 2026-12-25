import type { AppEnv, BrandSiteConfig } from '@joai/core'

const DISTRIBUTION_URLS: Record<AppEnv, string> = {
  local: 'https://raw.githubusercontent.com/JoAiHQ/warps/refs/heads/dev/catalog/devnet/distribution.json',
  devnet: 'https://raw.githubusercontent.com/JoAiHQ/warps/refs/heads/dev/catalog/devnet/distribution.json',
  testnet: 'https://raw.githubusercontent.com/JoAiHQ/warps/refs/heads/main/catalog/mainnet/distribution.json',
  mainnet: 'https://raw.githubusercontent.com/JoAiHQ/warps/refs/heads/main/catalog/mainnet/distribution.json',
}

type DistributionApp = { slug: string; site?: BrandSiteConfig }
type Distribution = { apps: DistributionApp[] }

const TTL_MS = 60 * 60 * 1000 // 1 hour
const cache = new Map<string, { data: Distribution; expiresAt: number }>()

export class DistributionResource {
  async getBrandSiteConfig(env: AppEnv, brandSlug: string): Promise<BrandSiteConfig | null> {
    const url = DISTRIBUTION_URLS[env]
    const distribution = await this.fetchDistribution(url)
    return distribution?.apps.find((a) => a.slug === brandSlug)?.site ?? null
  }

  private async fetchDistribution(url: string): Promise<Distribution | null> {
    const cached = cache.get(url)
    if (cached && cached.expiresAt > Date.now()) return cached.data

    const response = await fetch(url)
    if (!response.ok) return null

    const data: Distribution = await response.json()
    cache.set(url, { data, expiresAt: Date.now() + TTL_MS })
    return data
  }
}
