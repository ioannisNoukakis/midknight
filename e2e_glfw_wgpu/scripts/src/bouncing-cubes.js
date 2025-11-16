let NUM_INSTANCES_PER_ROW = 10;
let SPACE_BETWEEN = 3.0;

export function init() {
  log("Game script initializing...");

  const initialActor = {
    id: "player",
    instances: getInstances(0.0),
  };

  loadActor(initialActor, "assets/cube.obj");
  log("Player actor loaded");
}

export function update(deltaTime) {
  const updatedActors = [
    {
      id: "player",
      instances: getInstances(deltaTime)
    }
  ];

  updateActors(updatedActors);
}

export function onEvent(eventType, data) {
  log(`Event received: ${eventType}`);
}

function getInstances(deltaTime) {
  return new Array(NUM_INSTANCES_PER_ROW).fill(0)
    .flatMap((_, z) => new Array(NUM_INSTANCES_PER_ROW).fill(0)
      .map((_, x) => {
        const posX = SPACE_BETWEEN * (x - NUM_INSTANCES_PER_ROW / 2.0);
        const posZ = SPACE_BETWEEN * (z - NUM_INSTANCES_PER_ROW / 2.0);
        return {
          position: {x: posX, y: Math.sin(deltaTime * 0.005 + z + x) * 2.0, z: posZ},
          rotation: {x: 0.0, y: 0.0, z: 0.0, w: 1.0}
        };
      })
    );
}