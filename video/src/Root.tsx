import React from "react";
import { Composition } from "remotion";
import { MerdibanFilm } from "./MerdibanFilm";

export const RemotionRoot: React.FC = () => {
  return (
    <Composition
      id="MerdibanTanitim"
      component={MerdibanFilm}
      durationInFrames={3600}
      fps={30}
      width={1920}
      height={1080}
    />
  );
};
