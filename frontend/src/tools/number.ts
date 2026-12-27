import { translate } from '../localization/translate'

export function formatNumber(value: number, precision = 6): string {
  return Number.isFinite(value)
    ? String(Number(value.toPrecision(precision)))
    : translate('no value')
}
