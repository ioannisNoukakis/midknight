export function init() {
  log("Init called");
}

export function update(deltaTime) {
  log(`Update called with deltaTime: ${deltaTime}`);
}

export function onEvent(eventType, data) {
  log(`Event received: ${eventType}`);
}