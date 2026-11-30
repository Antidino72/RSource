RSource.logger.info("Game script loaded");

globalThis.onStart = () => {
    RSource.logger.info("Game started");
    void RSource.player.setSpeed(9).catch(error => {
        RSource.logger.error(`Unable to set player speed: ${error}`);
    });
};

globalThis.onUpdate = (_deltaSeconds) => {};
