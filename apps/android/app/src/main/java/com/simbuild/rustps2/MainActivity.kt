package com.simbuild.rustps2

import android.content.Intent
import android.net.Uri
import android.os.Bundle
import androidx.activity.ComponentActivity
import androidx.activity.compose.setContent
import androidx.activity.compose.rememberLauncherForActivityResult
import androidx.activity.result.contract.ActivityResultContracts
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.*
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.verticalScroll
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.items
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.automirrored.filled.ArrowBack
import androidx.compose.material.icons.filled.Add
import androidx.compose.material.icons.filled.CheckCircle
import androidx.compose.material.icons.filled.Menu
import androidx.compose.material.icons.filled.Memory
import androidx.compose.material.icons.filled.PlayArrow
import androidx.compose.material.icons.filled.Settings
import androidx.compose.material.icons.filled.FolderOpen
import androidx.compose.material.icons.filled.Gamepad
import androidx.compose.material.icons.filled.Info
import androidx.compose.material.icons.filled.Refresh
import androidx.compose.material.icons.filled.Storage
import androidx.compose.material.icons.filled.WarningAmber
import androidx.compose.material3.*
import androidx.compose.runtime.*
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import androidx.documentfile.provider.DocumentFile

private val Ink = Color(0xFF080D18)
private val Panel = Color(0xFF111A2A)
private val PanelAlt = Color(0xFF0D1524)
private val Cyan = Color(0xFF43E7F5)
private val PrimaryText = Color(0xFFF3F7FF)
private val Muted = Color(0xFF91A0B8)
private val Stroke = Color(0xFF243247)
private val Green = Color(0xFF83F0B5)
private val Amber = Color(0xFFFFC76B)

private enum class SetupPage { Welcome, Bios, Games, Home }

class MainActivity : ComponentActivity() {
    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        window.statusBarColor = android.graphics.Color.rgb(8, 13, 24)
        window.navigationBarColor = android.graphics.Color.rgb(8, 13, 24)
        window.decorView.systemUiVisibility = 0
        setContent { RustPs2App() }
    }
}

@Composable
private fun RustPs2App() {
    var page by remember { mutableStateOf(SetupPage.Welcome) }
    var biosUri by remember { mutableStateOf<Uri?>(null) }
    var biosFiles by remember { mutableStateOf<List<DocumentFile>>(emptyList()) }
    var biosMessage by remember { mutableStateOf("No BIOS folder selected") }
    var gameUri by remember { mutableStateOf<Uri?>(null) }
    var games by remember { mutableStateOf<List<DocumentFile>>(emptyList()) }
    var selectedGame by remember { mutableStateOf<DocumentFile?>(null) }
    var notice by remember { mutableStateOf<String?>(null) }
    var demoResult by remember { mutableStateOf<String?>(null) }
    var menuExpanded by remember { mutableStateOf(false) }
    var settingsOpen by remember { mutableStateOf(false) }
    val context = LocalContext.current

    val biosPicker = rememberLauncherForActivityResult(ActivityResultContracts.OpenDocumentTree()) { uri ->
        if (uri != null) {
            try {
                val flags = Intent.FLAG_GRANT_READ_URI_PERMISSION or Intent.FLAG_GRANT_WRITE_URI_PERMISSION
                // Persist permission so the folder can be used after the app restarts.
                context.contentResolver.takePersistableUriPermission(uri, flags)
            } catch (_: Exception) { }
            biosUri = uri
            val root = DocumentFile.fromTreeUri(context, uri)
            val found = root?.listFiles()?.filter { it.isFile && it.name?.substringAfterLast('.', "")?.lowercase() in setOf("bin", "rom", "img") }.orEmpty()
            biosFiles = found
            biosMessage = if (found.isNotEmpty()) {
                "Found ${found.size} possible BIOS file(s). File format and compatibility still need verification."
            } else {
                "Folder selected, but no .bin, .rom or .img file was found at its top level."
            }
        }
    }

    val gamePicker = rememberLauncherForActivityResult(ActivityResultContracts.OpenDocumentTree()) { uri ->
        if (uri != null) {
            try {
                val flags = Intent.FLAG_GRANT_READ_URI_PERMISSION or Intent.FLAG_GRANT_WRITE_URI_PERMISSION
                context.contentResolver.takePersistableUriPermission(uri, flags)
            } catch (_: Exception) { }
            gameUri = uri
            val root = DocumentFile.fromTreeUri(context, uri)
            games = root?.listFiles()?.filter {
                it.isFile && it.name?.substringAfterLast('.', "")?.lowercase() in setOf("iso", "chd", "cso", "zso")
            }?.sortedBy { it.name?.lowercase() }.orEmpty()
            selectedGame = null
            notice = if (games.isEmpty()) "No .iso, .chd, .cso or .zso files found at the selected folder's top level." else null
        }
    }

    val singleGamePicker = rememberLauncherForActivityResult(ActivityResultContracts.OpenDocument()) { uri ->
        if (uri != null) {
            val ext = uri.lastPathSegment?.substringAfterLast('.', "")?.lowercase().orEmpty()
            if (ext !in setOf("iso", "chd", "cso", "zso")) {
                notice = "Unsupported file type. Choose an .iso, .chd, .cso or .zso game image."
            } else {
                try { context.contentResolver.takePersistableUriPermission(uri, Intent.FLAG_GRANT_READ_URI_PERMISSION) } catch (_: Exception) { }
                val picked = DocumentFile.fromSingleUri(context, uri)
                if (picked != null && games.none { it.uri == picked.uri }) games = (games + picked).sortedBy { it.name?.lowercase() }
                selectedGame = picked
                notice = "Game file added. The PS2 game-boot engine is not implemented in this prototype."
                page = SetupPage.Home
            }
        }
    }

    MaterialTheme(
        colorScheme = darkColorScheme(
            primary = Cyan,
            onPrimary = Ink,
            background = Ink,
            surface = Panel,
            onSurface = PrimaryText,
            secondary = Muted
        )
    ) {
        Surface(modifier = Modifier.fillMaxSize(), color = Ink) {
            Column(
                modifier = Modifier.fillMaxSize().statusBarsPadding().navigationBarsPadding()
                    .padding(horizontal = 22.dp, vertical = 14.dp),
                verticalArrangement = Arrangement.spacedBy(18.dp)
            ) {
                if (page == SetupPage.Home) {
                    Row(Modifier.fillMaxWidth(), verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(12.dp)) {
                        Box {
                            IconButton(onClick = { menuExpanded = true }) { Icon(Icons.Default.Menu, contentDescription = "Open menu", tint = PrimaryText) }
                            DropdownMenu(expanded = menuExpanded, onDismissRequest = { menuExpanded = false }) {
                                DropdownMenuItem(text = { Text("BIOS setup") }, leadingIcon = { Icon(Icons.Default.Memory, contentDescription = null) }, onClick = { menuExpanded = false; page = SetupPage.Bios })
                                DropdownMenuItem(text = { Text("Boot BIOS") }, leadingIcon = { Icon(Icons.Default.PlayArrow, contentDescription = null) }, onClick = { menuExpanded = false; notice = "BIOS boot is unavailable: the PS2 system boot sequence and hardware emulation are not implemented." })
                                DropdownMenuItem(text = { Text("Settings") }, leadingIcon = { Icon(Icons.Default.Settings, contentDescription = null) }, onClick = { menuExpanded = false; settingsOpen = true })
                                DropdownMenuItem(text = { Text("Add game folder") }, leadingIcon = { Icon(Icons.Default.FolderOpen, contentDescription = null) }, onClick = { menuExpanded = false; gamePicker.launch(null) })
                            }
                        }
                        Column(Modifier.weight(1f), verticalArrangement = Arrangement.spacedBy(1.dp)) {
                            Text("RustPS2", fontSize = 20.sp, color = PrimaryText, fontWeight = FontWeight.Bold)
                            Text("GAME LIBRARY", fontSize = 9.sp, color = Muted, letterSpacing = 1.4.sp)
                        }
                        IconButton(onClick = { singleGamePicker.launch(arrayOf("*/*")) }) { Icon(Icons.Default.Add, contentDescription = "Add game", tint = Cyan, modifier = Modifier.size(28.dp)) }
                    }
                    StatusHeader(coreStatus = NativeCore.status())
                } else {
                    StatusHeader(coreStatus = NativeCore.status())
                    BrandHeader()
                    StepProgress(active = when (page) { SetupPage.Welcome -> 0; SetupPage.Bios -> 1; SetupPage.Games -> 2; SetupPage.Home -> 2 })
                }
                Box(Modifier.weight(1f).fillMaxWidth()) {
                when (page) {
                    SetupPage.Welcome -> WelcomeScreen(
                        demoResult = demoResult,
                        onRunDemo = { demoResult = NativeCore.runSyntheticDemo() },
                        onContinue = { page = SetupPage.Bios }
                    )
                    SetupPage.Bios -> BiosScreen(
                        message = biosMessage,
                        selected = biosUri != null,
                        hasCandidate = biosFiles.isNotEmpty(),
                        onPick = { biosPicker.launch(null) },
                        onBack = { page = SetupPage.Welcome },
                        onContinue = { page = SetupPage.Games }
                    )
                    SetupPage.Games -> GamesScreen(
                        games = games,
                        selectedGame = selectedGame,
                        hasFolder = gameUri != null,
                        notice = notice,
                        onPickFolder = { gamePicker.launch(null) },
                        onSelectGame = { selectedGame = it; notice = "Game selected. The PS2 game-boot engine is not implemented yet." },
                        onBack = { page = SetupPage.Bios },
                        onSkip = { page = SetupPage.Home }
                    )
                    SetupPage.Home -> HomeScreen(
                        games = games,
                        selectedGame = selectedGame,
                        notice = notice,
                        onAddGame = { singleGamePicker.launch(arrayOf("*/*")) },
                        onAddFolder = { gamePicker.launch(null) },
                        onSelectGame = { selectedGame = it; notice = null },
                        onBootGame = { game ->
                            selectedGame = game
                            notice = "Cannot boot ${game.name ?: "this game"} yet. The Rust core does not implement the PS2 boot sequence, IOP, VU, GS renderer, or full Emotion Engine."
                        }
                    )
                }
                }
                if (settingsOpen) {
                    AlertDialog(
                        onDismissRequest = { settingsOpen = false },
                        title = { Text("RustPS2 settings") },
                        text = {
                            Column(verticalArrangement = Arrangement.spacedBy(12.dp)) {
                                Text("BIOS folder: ${if (biosUri != null) "selected" else "not selected"}")
                                Text("Renderer: unavailable — no PS2 graphics backend is implemented.")
                                Text("Audio: unavailable — SPU2 emulation is not implemented.")
                                Text("Game boot: unavailable — the current core is a prototype.")
                            }
                        },
                        confirmButton = { TextButton(onClick = { settingsOpen = false; page = SetupPage.Bios }) { Text("BIOS setup") } },
                        dismissButton = { TextButton(onClick = { settingsOpen = false }) { Text("Close") } }
                    )
                }
            }
        }
    }
}

@Composable
private fun HomeScreen(
    games: List<DocumentFile>,
    selectedGame: DocumentFile?,
    notice: String?,
    onAddGame: () -> Unit,
    onAddFolder: () -> Unit,
    onSelectGame: (DocumentFile) -> Unit,
    onBootGame: (DocumentFile) -> Unit
) {
    Column(Modifier.fillMaxSize(), verticalArrangement = Arrangement.spacedBy(12.dp)) {
        Text("Your library", fontSize = 27.sp, color = PrimaryText, fontWeight = FontWeight.Bold)
        Text("Tap + to add a game file, or scan a folder. Game boot is not available until the real PS2 core is implemented.", fontSize = 12.sp, lineHeight = 18.sp, color = Muted)
        if (notice != null) {
            Surface(color = PanelAlt, shape = RoundedCornerShape(14.dp), border = androidx.compose.foundation.BorderStroke(1.dp, Amber)) {
                Row(Modifier.fillMaxWidth().padding(12.dp), horizontalArrangement = Arrangement.spacedBy(8.dp), verticalAlignment = Alignment.Top) {
                    Icon(Icons.Default.Info, contentDescription = null, tint = Amber, modifier = Modifier.size(18.dp))
                    Text(notice, color = PrimaryText, fontSize = 11.sp, lineHeight = 16.sp)
                }
            }
        }
        if (games.isEmpty()) {
            Box(Modifier.weight(1f).fillMaxWidth(), contentAlignment = Alignment.Center) {
                Column(horizontalAlignment = Alignment.CenterHorizontally, verticalArrangement = Arrangement.spacedBy(12.dp)) {
                    Icon(Icons.Default.Gamepad, contentDescription = null, tint = Cyan, modifier = Modifier.size(48.dp))
                    Text("No games added", fontSize = 19.sp, color = PrimaryText, fontWeight = FontWeight.Bold)
                    Text("Tap + to pick a game image, or add a folder.", fontSize = 12.sp, color = Muted)
                    PrimaryButton("Add game", onAddGame)
                    SecondaryButton("Add game folder", onAddFolder)
                }
            }
        } else {
            Row(Modifier.fillMaxWidth(), verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.SpaceBetween) {
                SectionLabel("${games.size} GAME FILE(S)")
                TextButton(onClick = onAddFolder) { Text("Scan folder", color = Cyan) }
            }
            LazyColumn(Modifier.weight(1f), verticalArrangement = Arrangement.spacedBy(9.dp)) {
                items(games, key = { it.uri.toString() }) { game ->
                    val chosen = selectedGame?.uri == game.uri
                    Surface(
                        modifier = Modifier.fillMaxWidth().clickable { onSelectGame(game) },
                        color = if (chosen) Color(0xFF122A36) else Panel,
                        shape = RoundedCornerShape(16.dp),
                        border = androidx.compose.foundation.BorderStroke(1.dp, if (chosen) Cyan else Stroke)
                    ) {
                        Row(Modifier.padding(13.dp), verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(12.dp)) {
                            Box(Modifier.size(48.dp).clip(RoundedCornerShape(12.dp)).background(Color(0xFF17283A)), contentAlignment = Alignment.Center) {
                                Icon(Icons.Default.Gamepad, contentDescription = null, tint = Cyan, modifier = Modifier.size(23.dp))
                            }
                            Column(Modifier.weight(1f), verticalArrangement = Arrangement.spacedBy(4.dp)) {
                                Text(game.name ?: "Unnamed game", color = PrimaryText, fontSize = 13.sp, fontWeight = FontWeight.SemiBold, maxLines = 2, overflow = TextOverflow.Ellipsis)
                                Text("Detected file · boot not implemented", color = Muted, fontSize = 10.sp)
                            }
                            IconButton(onClick = { onBootGame(game) }) { Icon(Icons.Default.PlayArrow, contentDescription = "Boot game", tint = Amber) }
                        }
                    }
                }
            }
            PrimaryButton("Boot selected game", onClick = { selectedGame?.let(onBootGame) }, enabled = selectedGame != null)
        }
    }
}

@Composable
private fun StatusHeader(coreStatus: String) {
    Column(verticalArrangement = Arrangement.spacedBy(5.dp)) {
        Row(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.SpaceBetween, verticalAlignment = Alignment.CenterVertically) {
            Text("RUSTPS2  ·  PREVIEW", fontSize = 9.sp, color = Muted, letterSpacing = 1.1.sp)
            Text("ANDROID", fontSize = 9.sp, color = Cyan, letterSpacing = 1.1.sp)
        }
        Text(
            coreStatus,
            fontSize = 10.sp,
            color = if (coreStatus.startsWith("Rust bridge connected")) Green else Amber,
            maxLines = 1,
            overflow = TextOverflow.Ellipsis
        )
    }
}

@Composable
private fun BrandHeader() {
    Row(verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(11.dp)) {
        Box(
            modifier = Modifier.size(42.dp).clip(RoundedCornerShape(14.dp)).background(Cyan),
            contentAlignment = Alignment.Center
        ) { Text("R", color = Ink, fontSize = 23.sp, fontWeight = FontWeight.Black) }
        Column(verticalArrangement = Arrangement.spacedBy(1.dp)) {
            Text("RustPS2", fontSize = 19.sp, color = PrimaryText, fontWeight = FontWeight.Bold)
            Text("PLAY YOUR CLASSICS", fontSize = 9.sp, color = Muted, letterSpacing = 1.4.sp)
        }
    }
}

@Composable
private fun StepProgress(active: Int) {
    Row(horizontalArrangement = Arrangement.spacedBy(7.dp), verticalAlignment = Alignment.CenterVertically) {
        repeat(3) { index ->
            Box(
                Modifier.width(if (index == active) 30.dp else 8.dp).height(5.dp)
                    .clip(CircleShape).background(if (index == active) Cyan else Stroke)
            )
        }
        Spacer(Modifier.width(4.dp))
        Text("STEP ${active + 1} OF 3", fontSize = 9.sp, color = Muted, letterSpacing = 1.sp)
    }
}

@Composable
private fun WelcomeScreen(
    demoResult: String?,
    onRunDemo: () -> Unit,
    onContinue: () -> Unit
) {
    Column(Modifier.fillMaxSize(), verticalArrangement = Arrangement.spacedBy(10.dp)) {
        // Keep the primary action pinned to the bottom; only the welcome content scrolls.
        Column(
            Modifier.weight(1f).fillMaxWidth().verticalScroll(rememberScrollState()),
            verticalArrangement = Arrangement.spacedBy(14.dp)
        ) {
            Box(
                Modifier.fillMaxWidth().height(132.dp).clip(RoundedCornerShape(24.dp))
                    .background(Color(0xFF0D1E30)).border(1.dp, Color(0xFF17344A), RoundedCornerShape(24.dp)),
                contentAlignment = Alignment.Center
            ) {
                Column(horizontalAlignment = Alignment.CenterHorizontally, verticalArrangement = Arrangement.spacedBy(4.dp)) {
                    Text("PS2", fontSize = 42.sp, fontWeight = FontWeight.Black, color = Cyan, letterSpacing = 2.sp)
                    Text("CLASSICS, REIMAGINED", fontSize = 9.sp, color = Muted, letterSpacing = 2.sp)
                }
            }
            Column(verticalArrangement = Arrangement.spacedBy(6.dp)) {
                Text("Your games. Your way.", fontSize = 26.sp, lineHeight = 31.sp, color = PrimaryText, fontWeight = FontWeight.Bold)
                Text("A lightweight, Rust-powered PS2 emulator project for Android.", fontSize = 13.sp, lineHeight = 19.sp, color = Muted)
            }
            Surface(color = PanelAlt, shape = RoundedCornerShape(18.dp), border = androidx.compose.foundation.BorderStroke(1.dp, Stroke)) {
                Column(Modifier.padding(15.dp), verticalArrangement = Arrangement.spacedBy(11.dp)) {
                    SectionLabel("BEFORE YOU BEGIN")
                    NoteLine("•", "Provide your own legally obtained PS2 BIOS file.")
                    NoteLine("•", "Use game images from discs you own and have the right to use.")
                    NoteLine("•", "Compatibility and performance vary by device and game.")
                }
            }
            Surface(color = PanelAlt, shape = RoundedCornerShape(16.dp), border = androidx.compose.foundation.BorderStroke(1.dp, Stroke)) {
                Column(Modifier.fillMaxWidth().padding(13.dp), verticalArrangement = Arrangement.spacedBy(8.dp)) {
                    Text("RUST CORE SELF-TEST", fontSize = 9.sp, color = Cyan, fontWeight = FontWeight.SemiBold, letterSpacing = 1.2.sp)
                    Text("Runs two synthetic instructions through the native Rust CPU interpreter. This does not boot a PS2 game.", fontSize = 11.sp, lineHeight = 16.sp, color = Muted)
                    OutlinedButton(onClick = onRunDemo, modifier = Modifier.fillMaxWidth(), shape = RoundedCornerShape(12.dp)) {
                        Text("Run Rust CPU demo", color = Cyan, fontSize = 12.sp)
                    }
                    if (demoResult != null) Text(demoResult, color = if (demoResult.startsWith("Rust CPU demo passed")) Green else Amber, fontSize = 11.sp, lineHeight = 16.sp)
                }
            }
        }
        PrimaryButton("Next", onContinue)
        Text("No BIOS files or games are included.", fontSize = 10.sp, color = Muted, modifier = Modifier.align(Alignment.CenterHorizontally))
    }
}

@Composable
private fun BiosScreen(
    message: String,
    selected: Boolean,
    hasCandidate: Boolean,
    onPick: () -> Unit,
    onBack: () -> Unit,
    onContinue: () -> Unit
) {
    Column(Modifier.fillMaxSize(), verticalArrangement = Arrangement.spacedBy(15.dp)) {
        Column(verticalArrangement = Arrangement.spacedBy(7.dp)) {
            Text("Set up your BIOS", fontSize = 27.sp, lineHeight = 32.sp, color = PrimaryText, fontWeight = FontWeight.Bold)
            Text("Choose the folder containing your own PS2 BIOS files. Folder access uses Android’s system picker.", fontSize = 14.sp, lineHeight = 21.sp, color = Muted)
        }
        Surface(
            modifier = Modifier.fillMaxWidth().clickable(onClick = onPick),
            color = Panel, shape = RoundedCornerShape(18.dp), border = androidx.compose.foundation.BorderStroke(1.dp, if (hasCandidate) Color(0xFF285B4C) else Stroke)
        ) {
            Row(Modifier.padding(16.dp), verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(13.dp)) {
                Icon(Icons.Default.FolderOpen, contentDescription = null, tint = Cyan, modifier = Modifier.size(26.dp))
                Column(Modifier.weight(1f), verticalArrangement = Arrangement.spacedBy(5.dp)) {
                    Text(if (selected) "BIOS folder selected" else "Choose BIOS folder", color = PrimaryText, fontWeight = FontWeight.SemiBold, fontSize = 15.sp)
                    Text(if (selected) message else "Tap to browse device storage", color = Muted, fontSize = 11.sp, lineHeight = 16.sp)
                }
                Text("›", color = Muted, fontSize = 26.sp)
            }
        }
        Surface(color = PanelAlt, shape = RoundedCornerShape(18.dp), border = androidx.compose.foundation.BorderStroke(1.dp, Stroke)) {
            Column(Modifier.padding(17.dp), verticalArrangement = Arrangement.spacedBy(12.dp)) {
                SectionLabel("BIOS CHECK")
                NoteLine(if (hasCandidate) "✓" else "i", if (hasCandidate) "Potential BIOS file detected" else "Look for a BIOS image such as a .bin file")
                HorizontalDivider(color = Stroke)
                NoteLine("✓", "Folder access is granted by Android; no broad storage permission is requested.")
                if (selected && !hasCandidate) {
                    Row(horizontalArrangement = Arrangement.spacedBy(8.dp), verticalAlignment = Alignment.Top) {
                        Icon(Icons.Default.WarningAmber, contentDescription = null, tint = Amber, modifier = Modifier.size(18.dp))
                        Text("Select the folder where the BIOS file itself is located. This check only detects file extensions; it does not verify BIOS authenticity or compatibility.", color = Amber, fontSize = 11.sp, lineHeight = 16.sp)
                    }
                }
            }
        }
        Spacer(Modifier.weight(1f))
        PrimaryButton("Choose BIOS folder", onPick)
        PrimaryButton("Continue to games", onContinue, enabled = hasCandidate)
        SecondaryButton("Back", onBack)
    }
}

@Composable
private fun GamesScreen(
    games: List<DocumentFile>,
    selectedGame: DocumentFile?,
    hasFolder: Boolean,
    notice: String?,
    onPickFolder: () -> Unit,
    onSelectGame: (DocumentFile) -> Unit,
    onBack: () -> Unit,
    onSkip: () -> Unit
) {
    Column(Modifier.fillMaxSize(), verticalArrangement = Arrangement.spacedBy(13.dp)) {
        Column(verticalArrangement = Arrangement.spacedBy(7.dp)) {
            Text("Your game library", fontSize = 27.sp, lineHeight = 32.sp, color = PrimaryText, fontWeight = FontWeight.Bold)
            Text("Choose a folder with your own game images. Files are listed locally.", fontSize = 13.sp, lineHeight = 19.sp, color = Muted)
        }
        Surface(color = PanelAlt, shape = RoundedCornerShape(16.dp), border = androidx.compose.foundation.BorderStroke(1.dp, Stroke)) {
            Row(Modifier.fillMaxWidth().padding(14.dp), verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.SpaceBetween) {
                Column(verticalArrangement = Arrangement.spacedBy(4.dp)) {
                    SectionLabel("YOUR FILES")
                    Text("${games.size} game file(s) found", fontSize = 14.sp, color = PrimaryText, fontWeight = FontWeight.SemiBold)
                }
                TextButton(onClick = onPickFolder) {
                    Icon(Icons.Default.Refresh, contentDescription = null, tint = Cyan, modifier = Modifier.size(16.dp))
                    Spacer(Modifier.width(5.dp))
                    Text(if (hasFolder) "Rescan" else "Add folder", color = Cyan)
                }
            }
        }
        if (games.isEmpty()) {
            Box(Modifier.fillMaxWidth().weight(1f), contentAlignment = Alignment.Center) {
                Column(
                    Modifier.fillMaxWidth().clip(RoundedCornerShape(20.dp)).background(PanelAlt)
                        .border(1.dp, Stroke, RoundedCornerShape(20.dp)).padding(24.dp),
                    horizontalAlignment = Alignment.CenterHorizontally, verticalArrangement = Arrangement.spacedBy(10.dp)
                ) {
                    Icon(Icons.Default.Gamepad, contentDescription = null, tint = Cyan, modifier = Modifier.size(36.dp))
                    Text("No games yet", fontSize = 18.sp, color = PrimaryText, fontWeight = FontWeight.Bold)
                    Text("Add a folder containing .iso, .chd, .cso or .zso files.", fontSize = 12.sp, color = Muted, lineHeight = 18.sp)
                    if (notice != null) Text(notice, fontSize = 11.sp, color = Amber, lineHeight = 16.sp)
                }
            }
        } else {
            LazyColumn(Modifier.weight(1f), verticalArrangement = Arrangement.spacedBy(9.dp)) {
                items(games, key = { it.uri.toString() }) { game ->
                    val isSelected = selectedGame?.uri == game.uri
                    Surface(
                        modifier = Modifier.fillMaxWidth().clickable { onSelectGame(game) },
                        color = if (isSelected) Color(0xFF122A36) else Panel,
                        shape = RoundedCornerShape(16.dp),
                        border = androidx.compose.foundation.BorderStroke(1.dp, if (isSelected) Cyan else Stroke)
                    ) {
                        Row(Modifier.padding(13.dp), verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(12.dp)) {
                            Box(Modifier.size(48.dp).clip(RoundedCornerShape(12.dp)).background(Color(0xFF17283A)), contentAlignment = Alignment.Center) {
                                Icon(Icons.Default.Storage, contentDescription = null, tint = Cyan, modifier = Modifier.size(23.dp))
                            }
                            Column(Modifier.weight(1f), verticalArrangement = Arrangement.spacedBy(4.dp)) {
                                Text(game.name ?: "Unnamed game", color = PrimaryText, fontSize = 13.sp, fontWeight = FontWeight.SemiBold, maxLines = 2, overflow = TextOverflow.Ellipsis)
                                Text("${game.name?.substringAfterLast('.', "FILE")?.uppercase() ?: "FILE"} · Local file", color = Muted, fontSize = 10.sp)
                            }
                            if (isSelected) Icon(Icons.Default.CheckCircle, contentDescription = "Selected", tint = Cyan)
                        }
                    }
                }
            }
        }
        if (selectedGame != null) {
            Surface(color = PanelAlt, shape = RoundedCornerShape(14.dp), border = androidx.compose.foundation.BorderStroke(1.dp, Stroke)) {
                Row(Modifier.padding(12.dp), horizontalArrangement = Arrangement.spacedBy(9.dp), verticalAlignment = Alignment.Top) {
                    Icon(Icons.Default.Info, contentDescription = null, tint = Amber, modifier = Modifier.size(18.dp))
                    Text("Selected: ${selectedGame.name}. The emulator execution engine is not implemented yet; this prototype cannot boot games.", color = Muted, fontSize = 11.sp, lineHeight = 16.sp)
                }
            }
        }
        PrimaryButton(if (games.isEmpty()) "Add game folder" else "Add / change game folder", onPickFolder)
        SecondaryButton("Skip for now", onSkip)
        SecondaryButton("Back to BIOS setup", onBack)
    }
}

@Composable
private fun SectionLabel(text: String) {
    Text(text, fontSize = 9.sp, color = Muted, fontWeight = FontWeight.SemiBold, letterSpacing = 1.4.sp)
}

@Composable
private fun NoteLine(bullet: String, text: String) {
    Row(horizontalArrangement = Arrangement.spacedBy(10.dp), verticalAlignment = Alignment.Top) {
        Text(bullet, color = if (bullet == "✓") Green else Cyan, fontSize = 14.sp, fontWeight = FontWeight.Bold)
        Text(text, color = PrimaryText, fontSize = 12.sp, lineHeight = 17.sp)
    }
}

@Composable
private fun PrimaryButton(label: String, onClick: () -> Unit, enabled: Boolean = true) {
    Button(
        onClick = onClick,
        enabled = enabled,
        modifier = Modifier.fillMaxWidth().height(52.dp),
        shape = RoundedCornerShape(16.dp),
        colors = ButtonDefaults.buttonColors(containerColor = Cyan, contentColor = Ink, disabledContainerColor = Color(0xFF263546), disabledContentColor = Muted),
        elevation = ButtonDefaults.buttonElevation(defaultElevation = 0.dp)
    ) {
        Text(label, fontSize = 14.sp, fontWeight = FontWeight.Bold)
    }
}

@Composable
private fun SecondaryButton(label: String, onClick: () -> Unit) {
    OutlinedButton(
        onClick = onClick,
        modifier = Modifier.fillMaxWidth().height(48.dp),
        shape = RoundedCornerShape(15.dp),
        border = androidx.compose.foundation.BorderStroke(1.dp, Stroke),
        colors = ButtonDefaults.outlinedButtonColors(contentColor = PrimaryText)
    ) {
        Icon(Icons.AutoMirrored.Filled.ArrowBack, contentDescription = null, modifier = Modifier.size(16.dp), tint = Muted)
        Spacer(Modifier.width(8.dp))
        Text(label, fontSize = 13.sp)
    }
}
