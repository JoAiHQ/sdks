import type { IHttpService } from '@joai/core'
import type { Notification, NotificationChannel, NotificationSetting } from '@joai/core'

export class NotificationsResource {
  constructor(private readonly http: IHttpService) {}

  list(page = 1) {
    return this.http.get<Notification[]>(`notifications?page=${page}`)
  }

  getUnread() {
    return this.http.get<Notification[]>('notifications?unread')
  }

  getDismissedPushKeys() {
    return this.http.get<{ notificationKeys: string[] }>('notifications/dismissed-push-keys')
  }

  getSettings() {
    return this.http.get<NotificationSetting[]>('notifications/settings')
  }

  updateSettings(notificationType: string, channel: NotificationChannel) {
    return this.http.post<NotificationSetting[]>('notifications/settings', { ntype: notificationType, nchannel: channel })
  }

  getAgentSettings() {
    return this.http.get<{ mutedAgents: string[] }>('notifications/settings/agents')
  }

  toggleAgent(agentUuid: string) {
    return this.http.post<{ mutedAgents: string[] }>('notifications/settings/agents', { agent: agentUuid })
  }
}
