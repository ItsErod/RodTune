/** Windows reports RAM speed as the DDR data rate in MT/s. The clock in MHz is half of that. */
export function formatRamSpeed(mts: number): string {
  if (!mts || mts <= 0) return "unknown speed";
  const clock = mts / 2;
  return mts + " MT/s (" + (Number.isInteger(clock) ? clock : clock.toFixed(1)) + " MHz clock)";
}

export function ramSpeedText(hw: { ramConfiguredMhz: number; ramConfiguredMts?: number; ramSpeedDisplay?: string }): string {
  if (hw.ramSpeedDisplay && hw.ramSpeedDisplay !== "unknown speed") return hw.ramSpeedDisplay;
  return formatRamSpeed(hw.ramConfiguredMts || hw.ramConfiguredMhz);
}
