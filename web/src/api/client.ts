import type { Action } from "./generated/Action";
import type { CaseList } from "./generated/CaseList";
import type { ErrorCode } from "./generated/ErrorCode";
import type { GameId } from "./generated/GameId";
import type { GameView } from "./generated/GameView";
import type { ScenarioId } from "./generated/ScenarioId";

export interface ClientOptions {
  fetch?: typeof fetch;
  storage?: Pick<Storage, "getItem" | "setItem" | "removeItem">;
  newKey?: () => string;
  retries?: number;
  retryDelayMs?: (attempt: number) => number;
}
export interface Intent {
  readonly gameId: GameId;
  readonly action: Action;
  readonly ifMatch: string;
  readonly idempotencyKey: string;
}
export type StartResult =
  | { kind: "started"; gameId: GameId; view: GameView }
  | { kind: "exists"; gameId: GameId };
export type ActionResult =
  | { kind: "applied"; view: GameView }
  | { kind: "stale"; view: GameView }
  | { kind: "refused"; reason: string };
export interface ApiClient {
  listCases(): Promise<CaseList>;
  startGame(scenarioId: ScenarioId): Promise<StartResult>;
  getGame(gameId: GameId): Promise<GameView>;
  intend(view: GameView, action: Action): Intent;
  submit(intent: Intent): Promise<ActionResult>;
}
export class ApiFailure extends Error {
  constructor(readonly status: number, readonly code: ErrorCode, message: string) {
    super(message);
  }
}
export class NetworkFailure extends Error {}

export function createApiClient(_options: ClientOptions = {}): ApiClient {
  const todo = () => {
    throw new Error("not implemented");
  };
  return { listCases: todo, startGame: todo, getGame: todo, intend: todo, submit: todo };
}
