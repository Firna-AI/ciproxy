// The public part of the repository form: the switch "Also allow public
// repositories" with its risk text, off by default. While it is off, a
// caption says that the public repositories keep their current runners.
// While it is on, the public placement says where their trusted jobs run:
// Boat only, the default, or your machines and Boat.

import { StyleSheet, Text, View } from "react-native";
import { RadioCard, RadioCardGroup } from "@firna/ui/radio";
import { Switch } from "@firna/ui/switch";

import type { PublicPlacement } from "../../api/schema.ts";
import { text } from "../../components/text.ts";
import { publicRiskText } from "../../view/settings-repositories.ts";

const switchLabel = "Also allow public repositories";

export function PublicChoice({
  allowed,
  placement,
  note,
  disabled,
  onAllowed,
  onPlacement,
}: {
  allowed: boolean;
  placement: PublicPlacement;
  /** The caption while the switch is off, or null. */
  note: string | null;
  disabled: boolean;
  onAllowed: (value: boolean) => void;
  onPlacement: (value: PublicPlacement) => void;
}) {
  return (
    <View style={styles.stack}>
      <View style={styles.tight}>
        <View style={styles.toggle}>
          <Text style={[text.small, text.strong, styles.label]}>
            {switchLabel}
          </Text>
          <Switch
            value={allowed}
            onValueChange={onAllowed}
            disabled={disabled}
            accessibilityLabel={switchLabel}
          />
        </View>
        <Text style={text.caption}>{publicRiskText}</Text>
      </View>
      {!allowed ? (
        note === null ? null : (
          <Text style={text.caption}>{note}</Text>
        )
      ) : (
        <RadioCardGroup label="Where public jobs run">
          <RadioCard
            title="Boat only"
            body="Public jobs never run on your machines."
            checked={placement === "boat"}
            disabled={disabled}
            onPress={() => onPlacement("boat")}
          />
          <RadioCard
            title="Your machines and Boat"
            body="Public jobs use the same runners as private ones."
            checked={placement === "machines"}
            disabled={disabled}
            onPress={() => onPlacement("machines")}
          />
        </RadioCardGroup>
      )}
    </View>
  );
}

const styles = StyleSheet.create({
  stack: { gap: 16 },
  tight: { gap: 4 },
  toggle: {
    flexDirection: "row",
    alignItems: "center",
    justifyContent: "space-between",
    gap: 16,
  },
  label: { flexShrink: 1 },
});
