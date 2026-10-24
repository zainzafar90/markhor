import { readFile } from "node:fs/promises";

import { ARM_IDS, ARMS, type ArmId } from "./arm-spec.ts";
import {
  asObject,
  isObject,
  readNumber,
  readPositiveInt,
  readString,
  readStrings,
  SpecError,
} from "./spec-read.ts";

export type PlanSpec = {
  name: string;
  seed: number;
  repeats: number;
  concurrency: number;
  capMinutes: number;
  maxInfraReruns: number;
  bootstrapSamples: number;
  arms: ArmId[];
  tasks: string[];
  pins: Record<string, string>;
};

function readArms(names: string[], where: string): ArmId[] {
  return names.map((name) => {
    const arm = ARM_IDS.find((id) => id === name);

    if (arm === undefined) {
      throw new SpecError(`${where}.arms: unknown arm ${name}`);
    }

    const shape = ARMS[arm];

    if (shape.kind === "disabled") {
      throw new SpecError(`${where}.arms: ${arm} is disabled: ${shape.reason}`);
    }

    return arm;
  });
}

function readPins(value: unknown, where: string): Record<string, string> {
  if (value === undefined) {
    return {};
  }

  if (!isObject(value) || Object.values(value).some((pin) => typeof pin !== "string")) {
    throw new SpecError(`${where}.pins: expected { tool: version }`);
  }

  return Object.fromEntries(Object.entries(value).map(([tool, pin]) => [tool, String(pin)]));
}

export function parsePlan(value: unknown, where: string): PlanSpec {
  const plan = asObject(value, where);
  const capMinutes = readNumber(plan, "capMinutes", where);

  if (capMinutes <= 0) {
    throw new SpecError(`${where}.capMinutes: expected a positive number`);
  }

  const name = readString(plan, "name", where);

  if (!/^[a-z0-9][a-z0-9-]{0,63}$/.test(name)) {
    throw new SpecError(`${where}.name: expected kebab-case`);
  }

  return {
    name,
    seed: readNumber(plan, "seed", where),
    repeats: readPositiveInt(plan, "repeats", where),
    concurrency: readPositiveInt(plan, "concurrency", where),
    capMinutes,
    maxInfraReruns: readNumber(plan, "maxInfraReruns", where),
    bootstrapSamples: readPositiveInt(plan, "bootstrapSamples", where),
    arms: readArms(readStrings(plan, "arms", where), where),
    tasks: readStrings(plan, "tasks", where),
    pins: readPins(plan["pins"], where),
  };
}

export async function loadPlan(path: string): Promise<PlanSpec> {
  return parsePlan(JSON.parse(await readFile(path, "utf8")), path);
}

export type PlannedRun = { task: string; arm: ArmId; repeat: number };

/* runs in one cell go in order; review follows its author */
export function plannedCells(plan: PlanSpec): PlannedRun[][] {
  const cells: PlannedRun[][] = [];
  const review = plan.arms.includes("review");

  if (review && !plan.arms.includes("single-claude")) {
    throw new SpecError("the review arm reviews the single-claude run; add single-claude");
  }

  for (let repeat = 0; repeat < plan.repeats; repeat += 1) {
    for (const task of plan.tasks) {
      for (const arm of plan.arms) {
        if (arm === "review") {
          continue;
        }

        const cell: PlannedRun[] = [{ task, arm, repeat }];

        if (arm === "single-claude" && review) {
          cell.push({ task, arm: "review", repeat });
        }

        cells.push(cell);
      }
    }
  }

  return cells;
}
