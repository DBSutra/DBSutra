cask "dbsutra" do
  version "0.1.0-beta.1"
  sha256 :no_check

  url "https://github.com/DBSutra/DBSutra/releases/download/v#{version}/DBSutra-#{version}-universal.dmg"
  name "DBSutra"
  desc "Native GPU-accelerated multi-database IDE built with Rust and GPUI"
  homepage "https://dbsutra.cc.cd"

  depends_on macos: ">= :big_sur"

  app "DBSutra.app"
  binary "#{appdir}/DBSutra.app/Contents/MacOS/dbsutra"

  zap trash: [
    "~/Library/Application Support/dev.dbsutra.DBSutra",
    "~/Library/Caches/dev.dbsutra.DBSutra",
    "~/Library/Preferences/dev.dbsutra.DBSutra.plist",
  ]
end
