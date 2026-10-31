import type { ReactElement } from "react";

import type { AgentUsageSummary } from "../contract/agent/usage-summary-contract.ts";
import { HARNESS_LABEL } from "../harness/harness-choice.ts";
import {
  COUNT_COLUMNS,
  completeness,
  costCell,
  runsCell,
  tokenCell,
  type Cell,
  type Completeness,
  type SummaryLine,
} from "./usage-summary-model.ts";

const CHIP: Record<Completeness, string> = {
  exact: "exact",
  "lower-bound": "lower bound",
  "maybe-partial": "may be partial",
};

function NumberCell(props: { cell: Cell }): ReactElement {
  return (
    <td className="usage-num tabular" title={props.cell.exact}>
      {props.cell.text}
    </td>
  );
}

function LineCells(props: { line: SummaryLine }): ReactElement {
  return (
    <>
      <NumberCell cell={runsCell(props.line)} />
      {COUNT_COLUMNS.map((column) => (
        <NumberCell key={column.key} cell={tokenCell(props.line, column.key)} />
      ))}
      <NumberCell cell={costCell(props.line)} />
    </>
  );
}

function AgentRows(props: { agent: AgentUsageSummary }): ReactElement {
  const { agent } = props;

  return (
    <tbody className="usage-agent-rows">
      <tr className="usage-agent-row">
        <th scope="row">
          <span className="usage-agent">{HARNESS_LABEL[agent.harness]}</span>
          {completeness(agent) !== "exact" && (
            <span className="status-chip usage-chip-partial">{CHIP[completeness(agent)]}</span>
          )}
        </th>
        <LineCells line={agent} />
      </tr>
      {agent.models.map((model) => (
        <tr key={model.model} className="usage-model-row">
          <th scope="row" className="usage-model">
            {model.model === "" ? "model unknown" : model.model}
          </th>
          <LineCells line={model} />
        </tr>
      ))}
    </tbody>
  );
}

export function UsageSummaryTable(props: {
  agents: readonly AgentUsageSummary[];
  caption: string;
  busy: boolean;
}): ReactElement {
  return (
    <div className="usage-table-wrap" data-busy={props.busy}>
      <table className="usage-table" aria-busy={props.busy}>
        <caption className="visually-hidden">{props.caption}</caption>
        <thead>
          <tr>
            <th scope="col">Agent · model</th>
            <th scope="col" className="usage-num">
              Runs
            </th>
            {COUNT_COLUMNS.map((column) => (
              <th key={column.key} scope="col" className="usage-num">
                {column.label}
              </th>
            ))}
            <th scope="col" className="usage-num">
              Cost
            </th>
          </tr>
        </thead>
        {props.agents.map((agent) => (
          <AgentRows key={agent.harness} agent={agent} />
        ))}
      </table>
    </div>
  );
}
