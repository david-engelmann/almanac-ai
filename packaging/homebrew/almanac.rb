class Almanac < Formula
  desc "Drift gate for agent discovery catalogs (ARD, MCP server cards, OpenAPI, A2A, skills)"
  homepage "https://david-engelmann.github.io/almanac-ai/"
  version "0.1.0"
  license any_of: ["MIT", "Apache-2.0"]

  on_macos do
    if Hardware::CPU.arm?
      url "https://github.com/david-engelmann/almanac-ai/releases/download/v0.1.0/almanac-v0.1.0-aarch64-apple-darwin.tar.gz"
      sha256 "8e334e2475417e60969cdccfb1727cbe1ce6c11adacee8081f8c07a96257f153"
    else
      url "https://github.com/david-engelmann/almanac-ai/releases/download/v0.1.0/almanac-v0.1.0-x86_64-apple-darwin.tar.gz"
      sha256 "bf99636f5192157266876c64779640010f76fdfdc8b90b76709996a9ce66c51c"
    end
  end

  on_linux do
    if Hardware::CPU.arm?
      url "https://github.com/david-engelmann/almanac-ai/releases/download/v0.1.0/almanac-v0.1.0-aarch64-unknown-linux-gnu.tar.gz"
      sha256 "798ec3d09185ce937b26a6664630e8ddcc6995f295174eda50d10346ab964e7c"
    else
      url "https://github.com/david-engelmann/almanac-ai/releases/download/v0.1.0/almanac-v0.1.0-x86_64-unknown-linux-gnu.tar.gz"
      sha256 "e697e7f7c2dbf76e49849479edccfefbb468ac317fb371a4d6092fb492943a02"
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
