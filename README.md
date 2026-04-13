# DNS Filter App

A simple Windows app that protects your privacy by blocking trackers at the DNS level. No technical knowledge required.

## What It Does

When you enable protection, the app changes your DNS settings to filter out trackers and ads. This means:
- Less tracking across websites
- Fewer ads on websites
- Better privacy without any extra effort

## How to Use

1. Download the latest release from the Releases page
2. Run the installer
3. Open the app
4. Click **Enable Protection**
5. That's it! You're protected.

## Requirements

- Windows 10 or Windows 11
- Administrator permissions (the app needs this to change DNS settings)

## Protection Levels

- **Basic:** Blocks ads and common trackers (recommended for most users)
- **Strict:** Blocks more trackers and telemetry

You can change this anytime using the dropdown in the app.

## FAQ

### Is this free?
Yes, completely free and open source.

### Will this slow down my internet?
No, DNS filtering adds almost no noticeable delay.

### Do I need to keep the app open?
You can minimize it to the system tray. It runs quietly in the background.

### How do I disable it?
Click the "Disable Protection" button in the app. This restores your original DNS settings.

### Does this make me completely anonymous?
No. This blocks trackers at the DNS level, but it doesn't hide your IP address or encrypt your traffic. For stronger privacy, consider a VPN.

## Technical Details

The app works by changing your system's DNS servers to filtering DNS providers:
- Basic: AdGuard DNS (94.140.14.14 / 94.140.15.15)
- Strict: NextDNS (varies based on configuration)

## License

MIT License - see LICENSE file for details.