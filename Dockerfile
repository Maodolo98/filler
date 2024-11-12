FROM rust:1.65-buster

COPY ./maps                /filler/maps
COPY ./linux_robots        /filler/linux_robots
COPY ./linux_game_engine   /filler/linux_game_engine

WORKDIR /filler/

ENTRYPOINT ["/bin/bash"]
