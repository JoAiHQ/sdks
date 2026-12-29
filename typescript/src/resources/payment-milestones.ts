export type PaymentMilestoneTrigger = 'on_acceptance' | 'after_days' | 'manual'

export type PaymentMilestoneStatus = 'pending' | 'triggered' | 'paid' | 'voided'

export type ProposalPaymentMilestoneInput = {
  label: string
  percentageBasisPoints: number
  trigger: PaymentMilestoneTrigger
  triggerOffsetDays?: number | null
  dueDays?: number | null
}

export type ProposalPaymentMilestone = {
  id: string | null
  label: string
  percentageBasisPoints: number
  trigger: PaymentMilestoneTrigger
  triggerOffsetDays: number | null
  dueDays: number | null
}

export type OrderPaymentMilestone = ProposalPaymentMilestone & {
  id: string
  netCents: number
  taxCents: number
  grossCents: number
  taxBreakdown: { rate: number; name: string | null; net: number; tax: number }[]
  status: PaymentMilestoneStatus
  triggeredAt: string | null
  paidAt: string | null
  paymentOrder: {
    id: string
    status: string
    total: number
    paymentUrl: string | null
  } | null
}
