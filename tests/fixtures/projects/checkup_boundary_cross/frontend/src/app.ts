import { getUser } from "../../backend/src/service";
export function load() { return getUser(); }