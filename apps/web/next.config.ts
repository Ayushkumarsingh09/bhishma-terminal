import type { NextConfig } from "next";

const nextConfig: NextConfig = {
  // Standalone output requires symlink privileges on Windows; enable in Docker builds.
  output: process.env.DOCKER_BUILD === "1" ? "standalone" : undefined,
  poweredByHeader: false,
};

export default nextConfig;
