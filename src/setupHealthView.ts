import type { IntegrityReport, StorageState } from "./api";
import type { SetupModel, SetupProvider } from "./setupApi";

export type HealthStatus = "ready" | "action" | "blocked" | "unknown";
export type Reading = { status: HealthStatus; label: string; detail: string };

export function modelReading(id: string, provider?: SetupProvider, modelListed?: boolean): Reading {
  if (!id) return { status: "action", label: "Choose a model", detail: "Select an installed model to start a new chat." };

  const model = provider?.models.find((candidate) => candidate.id === id || candidate.runtime_id === id);
  if (model) return describeListedModel(model, provider?.loaded_list_complete === true);
  if (modelListed === true) return { status: "ready", label: "Listed by provider", detail: "The provider lists this model. Its loaded state is unknown." };

  if (modelListed === false || (provider?.server === "reachable" && provider.model_list_complete)) {
    return { status: "action", label: "Model missing", detail: "Choose another model or install it in your provider." };
  }
  return { status: "unknown", label: "Model not verified", detail: "Check providers to confirm that the selected model is available." };
}

function describeListedModel(model: SetupModel, residencyKnown: boolean): Reading {
  if (model.loaded === true) return { status: "ready", label: "Loaded", detail: "The provider reports this model in memory." };
  if (model.loaded === false && residencyKnown) return { status: "ready", label: "Installed", detail: "The provider lists this model as installed. It is not currently loaded." };
  return { status: "ready", label: "Listed by provider", detail: "The provider lists this model. Its loaded state is unknown." };
}

export function storageReading(
  storage: StorageState | undefined,
  integrity: IntegrityReport | null | undefined,
  checkLabel: string,
): Reading {
  if (!storage) return { status: "unknown", label: "Status unavailable", detail: "Refresh health to check whether storage is open." };
  if (!storage.available) return { status: "blocked", label: "Recovery needed", detail: "Open recovery tools to inspect verified backups." };
  if (!integrity) {
    return {
      status: "unknown",
      label: "Open · integrity unchecked",
      detail: integrity === undefined ? "The last check could not be read." : "No recent integrity result is available.",
    };
  }
  return checkLabel === "Check passed"
    ? { status: "ready", label: "Last check passed", detail: "Your local database is open." }
    : { status: "action", label: "Review the last check", detail: "Open detailed diagnostics and inspect storage before restoring a backup." };
}
