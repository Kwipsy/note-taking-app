import 'package:material_ui/material_ui.dart';
import 'package:my_app/src/rust/frb_generated.dart';
import 'package:my_app/editor/editor_page.dart';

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
