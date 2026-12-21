import 'package:material_ui/material_ui.dart';
import 'package:flutter/services.dart';
import 'package:my_app/src/rust/api/blocks.dart';
import 'package:my_app/src/rust/frb_generated.dart';

Future<void> main() async {
  await RustLib.init();
  runApp(const MyApp());
}

class MyApp extends StatelessWidget {
  const MyApp({super.key});

  @override
  Widget build(BuildContext context) {
    return MaterialApp(
      title: 'My App',
      theme: ThemeData(colorSchemeSeed: Colors.indigo, useMaterial3: true),
      home: const EditorPage(),
    );
  }
}

class EditorPage extends StatefulWidget {
  const EditorPage({super.key});

  @override
  State<EditorPage> createState() => _EditorPageState();
}

class _EditorPageState extends State<EditorPage> {
  List<Block> _blocks = [];
  bool _loading = true;

  // One text controller and focus node per block, keyed by block id
  final Map<int, TextEditingController> _controllers = {};
  final Map<int, FocusNode> _focusNodes = {};

  @override
  void initState() {
    super.initState();
    _load();
  }

  @override
  void dispose() {
    for (final c in _controllers.values) {
      c.dispose();
    }
    for (final f in _focusNodes.values) {
      f.dispose();
    }
    super.dispose();
  }

  Future<void> _load() async {
    var blocks = await listChildren(parentId: null);
    if (blocks.isEmpty) {
      // First launch: start with one empty block
      await createBlock(
        parentId: null,
        blockType: 'paragraph',
        content: '',
        position: 0,
      );
      blocks = await listChildren(parentId: null);
    }
    setState(() {
      _blocks = blocks;
      _loading = false;
    });
  }

  TextEditingController _controllerFor(Block block) {
    return _controllers.putIfAbsent(
      block.id,
      () => TextEditingController(text: block.content),
    );
  }

  FocusNode _focusFor(int id) {
    return _focusNodes.putIfAbsent(id, () => FocusNode());
  }

  Future<void> _addBelow(int index) async {
    final newId = await createBlock(
      parentId: null,
      blockType: 'paragraph',
      content: '',
      position: _blocks[index].position + 1,
    );
    final blocks = await listChildren(parentId: null);
    setState(() => _blocks = blocks);

    // Wait for the new block to be drawn, then put the cursor in it
    WidgetsBinding.instance.addPostFrameCallback((_) {
      _focusNodes[newId]?.requestFocus();
    });
  }

  // Move the cursor into the block at [index], placing it at the end of the text
  void _focusBlock(int index) {
    final block = _blocks[index];
    _focusNodes[block.id]?.requestFocus();
    final c = _controllers[block.id];
    if (c != null) {
      c.selection = TextSelection.collapsed(offset: c.text.length);
    }
  }

  Future<void> _deleteAt(int index) async {
    final block = _blocks[index];
    final previous = _blocks[index - 1];

    await deleteBlock(id: block.id);
    final blocks = await listChildren(parentId: null);
    setState(() => _blocks = blocks);

    // After the screen has updated, clean up and move to the previous block
    WidgetsBinding.instance.addPostFrameCallback((_) {
      _controllers.remove(block.id)?.dispose();
      _focusNodes.remove(block.id)?.dispose();
      final newIndex = _blocks.indexWhere((b) => b.id == previous.id);
      if (newIndex != -1) _focusBlock(newIndex);
    });
  }

  KeyEventResult _onKey(int index, KeyEvent event) {
    if (event is! KeyDownEvent) return KeyEventResult.ignored;

    final block = _blocks[index];
    final controller = _controllerFor(block);
    final text = controller.text;
    final cursor = controller.selection.baseOffset.clamp(0, text.length);

    // Backspace in an empty block deletes it (but never the first block)
    if (event.logicalKey == LogicalKeyboardKey.backspace &&
        text.isEmpty &&
        index > 0) {
      _deleteAt(index);
      return KeyEventResult.handled;
    }

    // Up arrow on the first line moves to the previous block
    if (event.logicalKey == LogicalKeyboardKey.arrowUp &&
        index > 0 &&
        !text.substring(0, cursor).contains('\n')) {
      _focusBlock(index - 1);
      return KeyEventResult.handled;
    }

    // Down arrow on the last line moves to the next block
    if (event.logicalKey == LogicalKeyboardKey.arrowDown &&
        index < _blocks.length - 1 &&
        !text.substring(cursor).contains('\n')) {
      _focusBlock(index + 1);
      return KeyEventResult.handled;
    }

    // Anything else: let the text field handle it normally
    return KeyEventResult.ignored;
  }

  @override
  Widget build(BuildContext context) {
    if (_loading) {
      return const Scaffold(body: Center(child: CircularProgressIndicator()));
    }

    return Scaffold(
      body: Center(
        child: ConstrainedBox(
          constraints: const BoxConstraints(maxWidth: 720),
          child: ListView.builder(
            padding: const EdgeInsets.symmetric(vertical: 48, horizontal: 16),
            itemCount: _blocks.length,
            itemBuilder: (context, index) {
              final block = _blocks[index];
              return CallbackShortcuts(
                key: ValueKey(block.id),
                bindings: {
                  const SingleActivator(LogicalKeyboardKey.enter): () =>
                      _addBelow(index),
                },
                child: Focus(
                  onKeyEvent: (node, event) => _onKey(index, event),
                  child: TextField(
                    controller: _controllerFor(block),
                    focusNode: _focusFor(block.id),
                    autofocus: index == 0,
                    maxLines: null,
                    decoration: const InputDecoration(
                      border: InputBorder.none,
                      hintText: 'Type something...',
                    ),
                    onChanged: (text) =>
                        updateBlock(id: block.id, content: text),
                  ),
                ),
              );
            },
          ),
        ),
      ),
    );
  }
}
