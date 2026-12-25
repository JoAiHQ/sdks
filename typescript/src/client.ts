import { HttpService, getApiBaseUrl } from '@joai/core'
import type { AppEnv, IHttpService } from '@joai/core'
import { WarpClient, WarpChainEnv } from '@joai/warps'
import type { WarpLocale } from '@joai/warps'
import { AgentsResource } from './resources/agents.ts'
import { AccountingResource } from './resources/accounting.ts'
import { AuditLogsResource } from './resources/audit-logs.ts'
import { ExportsResource } from './resources/exports.ts'
import { AddressesResource } from './address/index.ts'
import { CommerceResource } from './commerce/index.ts'
import { AlertsResource } from './resources/alerts.ts'
import { ApiTokensResource } from './resources/api-tokens.ts'
import { CharactersResource } from './resources/characters.ts'
import { DeskResource } from './resources/desk.ts'
import { ElementsResource } from './resources/elements.ts'
import { EntitiesResource } from './resources/entities.ts'
import { McpResource } from './resources/mcp.ts'
import { SecretsResource } from './resources/secrets/index.ts'
import { AppointmentsResource } from './resources/appointments.ts'
import { StaffResource } from './resources/staff.ts'
import { ContentResource } from './resources/content.ts'
import { AuthResource } from './resources/auth.ts'
import { BillingResource } from './resources/billing.ts'
import { BlueprintsResource } from './resources/blueprints.ts'
import { CardsResource } from './resources/cards.ts'
import { CartsResource } from './resources/carts.ts'
import { CouponsResource } from './resources/coupons.ts'
import { ChangelogResource } from './resources/changelog.ts'
import { ContactsResource } from './resources/contacts.ts'
import { ContractsResource } from './resources/contracts.ts'
import { DocumentsResource } from './resources/documents.ts'
import { FlowsResource } from './resources/flows.ts'
import { FollowsResource } from './resources/follows.ts'
import { GoalsResource } from './resources/goals.ts'
import { HubResource } from './resources/hub.ts'
import { IngestionsResource } from './resources/ingestions.ts'
import { InquiriesResource } from './resources/inquiries.ts'
import { IntegrationsResource } from './resources/integrations.ts'
import { IntentsResource } from './resources/intents.ts'
import { ItemsResource } from './resources/items.ts'
import { LinksResource } from './resources/links.ts'
import { ChallengesResource } from './resources/challenges.ts'
import { CoursesResource } from './resources/courses.ts'
import { LoyaltyResource } from './resources/loyalty.ts'
import { InstallsResource } from './resources/installs.ts'
import { MobileResource } from './resources/mobile.ts'
import { StoreResource } from './resources/store.ts'
import { MediaResource } from './resources/media.ts'
import { MetricsResource } from './resources/metrics.ts'
import { AnalyticsResource } from './resources/analytics.ts'
import { MeetingsResource } from './resources/meetings.ts'
import { MemoriesResource } from './resources/memories.ts'
import { MessagesResource } from './resources/messages.ts'
import { MissionsResource } from './resources/missions.ts'
import { NotificationsResource } from './resources/notifications.ts'
import { OfficeResource } from './resources/office.ts'
import { OrdersResource } from './resources/orders.ts'

import { PersonaResource } from './resources/persona.ts'
import { PlacesResource } from './resources/places.ts'
import { RoutesResource } from './resources/routes.ts'
import { ProductsResource } from './resources/products.ts'
import { ProjectsResource } from './resources/projects.ts'
import { ProposalsResource } from './resources/proposals.ts'
import { RemindersResource } from './resources/reminders.ts'
import { RoomsResource } from './resources/rooms.ts'
import { ServicesResource } from './resources/services.ts'
import { ShortcutsResource } from './resources/shortcuts.ts'
import { SitesResource } from './resources/sites.ts'
import { SkillsResource } from './resources/skills.ts'
import { StatsResource } from './resources/stats.ts'
import { KvResource } from './resources/kv.ts'
import { SubscriptionsResource } from './resources/subscriptions.ts'
import { SwarmsResource } from './resources/swarms.ts'
import { TasksResource } from './resources/tasks.ts'
import { ContactStagesResource } from './resources/contact-stages.ts'
import { FunnelsResource } from './resources/funnels.ts'
import { TagsResource } from './resources/tags.ts'
import { TeamsResource } from './resources/teams.ts'
import { ArtifactsResource } from './resources/artifacts.ts'
import { CampaignsResource } from './resources/campaigns.ts'
import { AdsResource } from './resources/ads.ts'
import { AutomationsResource } from './resources/automations.ts'
import { SegmentsResource } from './resources/segments.ts'
import { UpdatesResource } from './resources/updates.ts'
import { EventSeriesResource } from './resources/event-series.ts'
import { SocialPostsResource } from './resources/social-posts.ts'
import { UpgradesResource } from './resources/upgrades.ts'
import { UsersResource } from './resources/users.ts'
import { VoiceResource } from './resources/voice.ts'
import { WalletsResource } from './resources/wallets.ts'
import { WorkspaceResource } from './resources/workspace.ts'
import { WarpsResource } from './resources/warps.ts'
import { HooksResource } from './resources/hooks.ts'
import { CachedHttpService } from './cache/cached-http.ts'
import { SkipCacheHttpService } from './cache/skip-cache-http.ts'
import type { CacheConfig } from './cache/types.ts'

export interface JoAiClientConfig {
  apiToken?: string
  team?: string
  env?: AppEnv
  locale?: string
  agentAuthKey?: string
  cache?: CacheConfig
  buildSecret?: string
  cartToken?: string | (() => string | null)
  customFetch?: typeof globalThis.fetch
  /** Fetch credential mode. Headless storefronts on team origins must use `omit` — team CORS is credential-less by design. */
  credentials?: RequestCredentials
}

function toWarpEnv(env: AppEnv): WarpChainEnv {
  if (env === 'devnet') return 'devnet'
  if (env === 'testnet') return 'testnet'
  return 'mainnet'
}

const getCacheNamespace = (config: JoAiClientConfig, baseUrl: string): string =>
  JSON.stringify({
    baseUrl,
    team: config.team ?? null,
    locale: config.locale ?? null,
    token: config.apiToken ?? null,
    agentAuthKey: config.agentAuthKey ?? null,
    buildSecret: config.buildSecret ?? null,
    cartToken: Boolean(config.cartToken),
    credentials: config.credentials ?? null,
  })

const createHttp = (config: JoAiClientConfig): IHttpService => {
  const apiBaseUrl = getApiBaseUrl(config.env ?? 'mainnet')
  const headers: Record<string, string> = {}
  if (config.team) headers['X-Team'] = config.team
  if (config.locale) headers['Accept-Language'] = config.locale
  if (config.agentAuthKey) headers['X-Agent-Auth-Key'] = config.agentAuthKey
  if (config.buildSecret) headers['X-Build-Secret'] = config.buildSecret

  const baseHttp = new HttpService(
    `${apiBaseUrl}/v1`,
    undefined,
    config.apiToken,
    { headers, csrfBaseUrl: apiBaseUrl, customFetch: config.customFetch, credentials: config.credentials, cartToken: config.cartToken },
  )

  const cache = config.cache
  return cache?.enabled !== false
    ? new CachedHttpService(
        baseHttp,
        cache?.overrides,
        cache?.defaultTtl,
        cache?.shared ? getCacheNamespace(config, apiBaseUrl) : undefined,
      )
    : baseHttp
}

export class JoAiClient {
  readonly http: IHttpService
  private readonly env: AppEnv
  private readonly config: JoAiClientConfig
  private skipCacheClient?: JoAiClient
  isReady = true
  hasApiToken = false

  readonly agents: AgentsResource
  readonly accounting: AccountingResource
  readonly auditLogs: AuditLogsResource
  readonly exports: ExportsResource
  readonly addresses: AddressesResource
  readonly commerce: CommerceResource
  readonly alerts: AlertsResource
  readonly apiTokens: ApiTokensResource
  readonly characters: CharactersResource
  readonly desk: DeskResource
  readonly elements: ElementsResource
  readonly entities: EntitiesResource
  readonly mcp: McpResource
  readonly appointments: AppointmentsResource
  readonly staff: StaffResource
  readonly content: ContentResource
  readonly auth: AuthResource
  readonly billing: BillingResource
  readonly blueprints: BlueprintsResource
  readonly cards: CardsResource
  readonly cart: CartsResource
  readonly changelog: ChangelogResource
  readonly contacts: ContactsResource
  readonly contracts: ContractsResource
  readonly documents: DocumentsResource
  readonly flows: FlowsResource
  readonly follows: FollowsResource
  readonly goals: GoalsResource
  readonly hub: HubResource
  readonly ingestions: IngestionsResource
  readonly inquiries: InquiriesResource
  readonly integrations: IntegrationsResource
  readonly intents: IntentsResource
  readonly items: ItemsResource
  readonly links: LinksResource
  readonly challenges: ChallengesResource
  readonly courses: CoursesResource
  readonly loyalty: LoyaltyResource
  readonly installs: InstallsResource
  readonly mobile: MobileResource
  readonly store: StoreResource
  readonly media: MediaResource
  readonly metrics: MetricsResource
  readonly analytics: AnalyticsResource
  readonly meetings: MeetingsResource
  readonly memories: MemoriesResource
  readonly messages: MessagesResource
  readonly missions: MissionsResource
  readonly notifications: NotificationsResource
  readonly office: OfficeResource
  readonly orders: OrdersResource
  readonly coupons: CouponsResource


  readonly persona: PersonaResource
  readonly places: PlacesResource
  readonly routes: RoutesResource
  readonly privateWarps: WarpsResource
  readonly products: ProductsResource
  readonly projects: ProjectsResource
  readonly proposals: ProposalsResource
  readonly reminders: RemindersResource
  readonly rooms: RoomsResource
  readonly secrets: SecretsResource
  readonly services: ServicesResource
  readonly shortcuts: ShortcutsResource
  readonly sites: SitesResource
  readonly skills: SkillsResource
  readonly stats: StatsResource
  readonly kv: KvResource
  readonly subscriptions: SubscriptionsResource
  readonly swarms: SwarmsResource
  readonly tasks: TasksResource
  readonly tags: TagsResource
  readonly contactStages: ContactStagesResource
  readonly funnels: FunnelsResource
  readonly teams: TeamsResource
  readonly artifacts: ArtifactsResource
  readonly campaigns: CampaignsResource
  readonly ads: AdsResource
  readonly automations: AutomationsResource
  readonly segments: SegmentsResource
  readonly updates: UpdatesResource
  readonly eventSeries: EventSeriesResource
  readonly socialPosts: SocialPostsResource
  readonly upgrades: UpgradesResource
  readonly users: UsersResource
  readonly voice: VoiceResource
  readonly wallets: WalletsResource
  readonly hooks: HooksResource
  readonly workspace: WorkspaceResource

  constructor(config: JoAiClientConfig, http?: IHttpService) {
    this.config = config
    this.env = config.env ?? 'mainnet'
    this.http = http ?? createHttp(config)

    this.agents = new AgentsResource(this.http)
    this.accounting = new AccountingResource(this.http)
    this.auditLogs = new AuditLogsResource(this.http)
    this.exports = new ExportsResource(this.http)
    this.addresses = new AddressesResource(this.http)
    this.commerce = new CommerceResource(this.http)
    this.alerts = new AlertsResource(this.http)
    this.apiTokens = new ApiTokensResource(this.http)
    this.characters = new CharactersResource(this.http)
    this.desk = new DeskResource(this.http)
    this.elements = new ElementsResource(this.http)
    this.entities = new EntitiesResource(this.http)
    this.mcp = new McpResource(this.http)
    this.appointments = new AppointmentsResource(this.http, config)
    this.staff = new StaffResource(this.http)
    this.content = new ContentResource(this.http)
    this.auth = new AuthResource(this.http)
    this.billing = new BillingResource(this.http)
    this.blueprints = new BlueprintsResource(this.http)
    this.cards = new CardsResource(this.http)
    this.cart = new CartsResource(this.http)
    this.changelog = new ChangelogResource(this.http)
    this.contacts = new ContactsResource(this.http)
    this.contracts = new ContractsResource(this.http)
    this.documents = new DocumentsResource(this.http)
    this.flows = new FlowsResource(this.http)
    this.follows = new FollowsResource(this.http)
    this.goals = new GoalsResource(this.http)
    this.hub = new HubResource(this.http)
    this.ingestions = new IngestionsResource(this.http)
    this.inquiries = new InquiriesResource(this.http)
    this.integrations = new IntegrationsResource(this.http)
    this.intents = new IntentsResource(this.http)
    this.items = new ItemsResource(this.http)
    this.links = new LinksResource(this.http)
    this.challenges = new ChallengesResource(this.http)
    this.courses = new CoursesResource(this.http)
    this.loyalty = new LoyaltyResource(this.http)
    this.installs = new InstallsResource(this.http)
    this.mobile = new MobileResource(this.http)
    this.store = new StoreResource(this.http)
    this.media = new MediaResource(this.http)
    this.metrics = new MetricsResource(this.http)
    this.analytics = new AnalyticsResource(this.http, config.env ?? 'mainnet')
    this.meetings = new MeetingsResource(this.http, config)
    this.memories = new MemoriesResource(this.http)
    this.messages = new MessagesResource(this.http)
    this.missions = new MissionsResource(this.http)
    this.notifications = new NotificationsResource(this.http)
    this.office = new OfficeResource(this.http)
    this.orders = new OrdersResource(this.http)
    this.coupons = new CouponsResource(this.http)

    this.persona = new PersonaResource(this.http)
    this.places = new PlacesResource(this.http)
    this.routes = new RoutesResource(this.http)
    this.privateWarps = new WarpsResource(this.http)
    this.products = new ProductsResource(this.http)
    this.projects = new ProjectsResource(this.http)
    this.proposals = new ProposalsResource(this.http)
    this.reminders = new RemindersResource(this.http)
    this.rooms = new RoomsResource(this.http)
    this.secrets = new SecretsResource(this.http)
    this.services = new ServicesResource(this.http)
    this.shortcuts = new ShortcutsResource(this.http)
    this.sites = new SitesResource(this.http)
    this.skills = new SkillsResource(this.http)
    this.stats = new StatsResource(this.http)
    this.kv = new KvResource(this.http)
    this.subscriptions = new SubscriptionsResource(this.http)
    this.swarms = new SwarmsResource(this.http)
    this.tasks = new TasksResource(this.http)
    this.tags = new TagsResource(this.http)
    this.contactStages = new ContactStagesResource(this.http)
    this.funnels = new FunnelsResource(this.http)
    this.teams = new TeamsResource(this.http)
    this.artifacts = new ArtifactsResource(this.http)
    this.campaigns = new CampaignsResource(this.http)
    this.ads = new AdsResource(this.http)
    this.automations = new AutomationsResource(this.http)
    this.segments = new SegmentsResource(this.http)
    this.updates = new UpdatesResource(this.http)
    this.eventSeries = new EventSeriesResource(this.http)
    this.socialPosts = new SocialPostsResource(this.http)
    this.upgrades = new UpgradesResource(this.http)
    this.users = new UsersResource(this.http)
    this.voice = new VoiceResource(this.http)
    this.wallets = new WalletsResource(this.http)
    this.hooks = new HooksResource(this.http)
    this.workspace = new WorkspaceResource(this.http)
  }

  /** Team-scoped client without mutating this instance. */
  withTeam(team?: string | null): JoAiClient {
    const client = new JoAiClient({ ...this.config, team: team ?? undefined })
    client.isReady = this.isReady
    client.hasApiToken = this.hasApiToken
    client.http.onNetworkError = this.http.onNetworkError
    client.http.onUnauthorized = this.http.onUnauthorized
    client.http.onSuccessfulResponse = this.http.onSuccessfulResponse
    client.http.onMaintenanceMode = this.http.onMaintenanceMode
    client.http.onTooManyRequests = this.http.onTooManyRequests
    return client
  }

  /** Same resources, but reads bypass the GET cache (e.g. `client.skipCache.meetings.listUpcoming()`). */
  get skipCache(): JoAiClient {
    this.skipCacheClient ??= new JoAiClient(this.config, new SkipCacheHttpService(this.http))
    return this.skipCacheClient
  }

  clearCache() {
    if (this.http instanceof CachedHttpService) this.http.clearCache()
  }

  subscribeCacheInvalidation(listener: (prefix: string) => void): () => void {
    return this.http instanceof CachedHttpService
      ? this.http.subscribeCacheInvalidation(listener)
      : () => {}
  }

  warps(locale: WarpLocale = 'en', currentUrl?: string): WarpClient {
    return new WarpClient({ env: toWarpEnv(this.env), currentUrl, preferences: { locale } }, { chains: [] })
  }
}

export function createClient(config: JoAiClientConfig): JoAiClient {
  return new JoAiClient(config)
}
