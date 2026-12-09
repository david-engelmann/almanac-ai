class Almanac < Formula
  desc "Drift gate for agent discovery catalogs (ARD, MCP server cards, OpenAPI, A2A, skills)"
  homepage "https://david-engelmann.github.io/almanac-ai/"
  version "0.1.0"
  license any_of: ["MIT", "Apache-2.0"]

  on_macos do
    if Hardware::CPU.arm?
      url "https://github.com/david-engelmann/almanac-ai/releases/download/v0.1.0/almanac-v0.1.0-aarch64-apple-darwin.tar.gz"
      sha256 "PENDING_V0_1_0_RELEASE_SHA256"
    else
      url "https://github.com/david-engelmann/almanac-ai/releases/download/v0.1.0/almanac-v0.1.0-x86_64-apple-darwin.tar.gz"
      sha256 "PENDING_V0_1_0_RELEASE_SHA256"
    end
  end

  on_linux do
    if Hardware::CPU.arm?
      url "https://github.com/david-engelmann/almanac-ai/releases/download/v0.1.0/almanac-v0.1.0-aarch64-unknown-linux-gnu.tar.gz"
      sha256 "PENDING_V0_1_0_RELEASE_SHA256"
    else
      url "https://github.com/david-engelmann/almanac-ai/releases/download/v0.1.0/almanac-v0.1.0-x86_64-unknown-linux-gnu.tar.gz"
      sha256 "PENDING_V0_1_0_RELEASE_SHA256"
    end
  end

  def install
    if File.exist?("almanac")
      bin.install "almanac"
    else
      bin.install Dir["almanac-v#{version}-*/almanac"].first
    end
  end

  test do
    assert_match "almanac #{version}", shell_output("#{bin}/almanac --version")
  end
end
