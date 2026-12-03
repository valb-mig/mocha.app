export type Device = 'desktop' | 'tablet' | 'mobile'

export const devices: Record<Device, { width: number; height: number }> = {
  desktop: { width: 1440, height: 900 },
  tablet: { width: 834, height: 1194 },
  mobile: { width: 390, height: 844 },
}
