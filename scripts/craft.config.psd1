# craft.config.psd1 - per-repo settings for start.ps1.
# Smoke arguments run with no window. Empty list = no such smoke.
@{
    Name        = 'horsecraft'
    Display     = 'HorseCraft'
    AppPackage  = 'horsecraft-app'
    AppBin      = 'horsecraft-app'
    AppSmoke    = @('--smoke')
    CliPackage  = 'horsecraft-mcp'
    CliBin      = 'horsecraft'
    CliSmoke    = @('demo')
    McpPackage  = 'horsecraft-mcp'
    McpBin      = 'horsecraft'
    McpArgs     = @('mcp')
    McpSmoke    = @()
    Installer   = $false
    Mcpb        = $false
    Floor       = $true
}
