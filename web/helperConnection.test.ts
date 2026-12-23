import assert from "node:assert/strict";
import test from "node:test";
import {
  HELPER_MISSING_STATUS,
  HELPER_POLL_MS,
  HELPER_REPAIR_STATUS,
  HelperAuthError,
  HelperNetworkError,
  chooseReconnect,
  clearHelperSession,
  displayStatus,
  friendlyHelperStatus,
  helperPorts,
  isNetworkFailure,
  isRawFetchError,
  isUnauthorized,
  loadHelperSession,
  saveHelperSession
} from "./src/helperConnection.ts";

test("poll interval stays between 2 and 3 seconds", () => {
  assert.equal(HELPER_POLL_MS >= 2000 && HELPER_POLL_MS <= 3000, true);
});

test("Firefox NetworkError is treated as a missing helper", () => {
  const error = new TypeError("NetworkError when attempting to fetch resource.");
  assert.equal(isNetworkFailure(error), true);
  assert.equal(isRawFetchError(error.message), true);
  assert.equal(friendlyHelperStatus(error, "Could not connect."), HELPER_MISSING_STATUS);
  assert.equal(displayStatus(error.message, false), HELPER_MISSING_STATUS);
  assert.equal(displayStatus(error.message, false).includes("NetworkError"), false);
});

test("401 asks the page to pair again", () => {
  const error = new HelperAuthError("Pairing token required.");
  assert.equal(isUnauthorized(error), true);
  assert.equal(friendlyHelperStatus(error, "Could not connect."), HELPER_REPAIR_STATUS);
  assert.equal(chooseReconnect(47821, "stale-token", ["stale-token"]), "pair");
});

test("reconnect waits, pairs, or connects from helper and token state", () => {
  assert.equal(chooseReconnect(null, "token"), "wait");
  assert.equal(chooseReconnect(47821, null), "pair");
  assert.equal(chooseReconnect(47822, "fresh-token"), "connect");
  assert.deepEqual(helperPorts(47823).slice(0, 3), [47823, 47821, 47822]);
});

test("session token storage round trips and clears", () => {
  const store = new Map<string, string>();
  const storage = {
    getItem: (key: string) => store.get(key) ?? null,
    setItem: (key: string, value: string) => {
      store.set(key, value);
    },
    removeItem: (key: string) => {
      store.delete(key);
    }
  };
  saveHelperSession(storage, { port: 47821, token: "abc" });
  assert.deepEqual(loadHelperSession(storage), { port: 47821, token: "abc" });
  clearHelperSession(storage);
  assert.equal(loadHelperSession(storage), null);
});

test("network helper errors stay friendly", () => {
  assert.equal(friendlyHelperStatus(new HelperNetworkError(), "Scan failed."), HELPER_MISSING_STATUS);
});
