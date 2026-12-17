
import 'dart:ui';
import 'package:flutter/material.dart';

void main() {
  runApp(const NexusApp());
}

class NexusApp extends StatelessWidget {
  const NexusApp({super.key});

  @override
  Widget build(BuildContext context) {
    return MaterialApp(
      debugShowCheckedModeBanner: false,
      title: 'NEXUS',
      theme: ThemeData.dark(),
      home: const NexusHome(),
    );
  }
}

class NexusHome extends StatefulWidget {
  const NexusHome({super.key});

  @override
  State<NexusHome> createState() => _NexusHomeState();
}

class _NexusHomeState extends State<NexusHome> {
  final address = TextEditingController();

  final List<String> tabs = ['Главная'];
  int selectedTab = 0;
  bool privateMode = false;
  bool adBlock = true;
  String currentPage = 'Твой интернет. Без границ.';

  void addTab() {
    setState(() {
      tabs.add('Новая вкладка');
      selectedTab = tabs.length - 1;
      currentPage = 'Новая вкладка';
      address.clear();
    });
  }

  void openPage(String value) {
    if (value.trim().isEmpty) return;

    setState(() {
      currentPage = value;
      tabs[selectedTab] = value;
      address.text = value;
    });
  }

  @override
  Widget build(BuildContext context) {
    return Scaffold(
      backgroundColor: const Color(0xFF080D18),
      body: Stack(
        children: [
          const Positioned(
            top: -100,
            left: -100,
            child: CircleAvatar(
              radius: 180,
              backgroundColor: Color(0x553C78B8),
            ),
          ),
          const Positioned(
            bottom: 100,
            right: -120,
            child: CircleAvatar(
              radius: 190,
              backgroundColor: Color(0x443E4B91),
            ),
          ),
          SafeArea(
            child: Column(
              children: [
                Padding(
                  padding: const EdgeInsets.all(18),
                  child: Row(
                    children: [
                      const Icon(
                        Icons.blur_on,
                        color: Color(0xFF9CDFFF),
                        size: 36,
                      ),
                      const SizedBox(width: 10),
                      const Text(
                        'NEXUS',
                        style: TextStyle(
                          fontSize: 25,
                          fontWeight: FontWeight.bold,
                          letterSpacing: 4,
                        ),
                      ),
                      const Spacer(),
                      IconButton(
                        onPressed: addTab,
                        icon: const Icon(Icons.add),
                      ),
                      IconButton(
                        onPressed: () {
                          setState(() => privateMode = !privateMode);
                        },
                        icon: Icon(
                          privateMode
                              ? Icons.visibility_off
                              : Icons.visibility,
                        ),
                      ),
                    ],
                  ),
                ),

                Padding(
                  padding: const EdgeInsets.symmetric(horizontal: 18),
                  child: ClipRRect(
                    borderRadius: BorderRadius.circular(22),
                    child: BackdropFilter(
                      filter: ImageFilter.blur(
                        sigmaX: 18,
                        sigmaY: 18,
                      ),
                      child: Container(
                        decoration: BoxDecoration(
                          color: Colors.white.withOpacity(0.10),
                          borderRadius: BorderRadius.circular(22),
                          border: Border.all(
                            color: Colors.white.withOpacity(0.18),
                          ),
                        ),
                        child: TextField(
                          controller: address,
                          onSubmitted: openPage,
                          style: const TextStyle(color: Colors.white),
                          decoration: InputDecoration(
                            hintText: 'Поиск или адрес сайта',
                            hintStyle: const TextStyle(
                              color: Colors.white60,
                            ),
                            prefixIcon: const Icon(
                              Icons.search,
                              color: Color(0xFF9CDFFF),
                            ),
                            border: InputBorder.none,
                            contentPadding:
                                const EdgeInsets.all(17),
                          ),
                        ),
                      ),
                    ),
                  ),
                ),

                const SizedBox(height: 18),

                SizedBox(
                  height: 45,
                  child: ListView.builder(
                    scrollDirection: Axis.horizontal,
                    itemCount: tabs.length,
                    itemBuilder: (context, index) {
                      return GestureDetector(
                        onTap: () {
                          setState(() {
                            selectedTab = index;
                            currentPage = tabs[index];
                            address.clear();
                          });
                        },
                        child: Container(
                          margin: const EdgeInsets.only(
                            left: 12,
                          ),
                          padding: const EdgeInsets.symmetric(
                            horizontal: 18,
                          ),
                          decoration: BoxDecoration(
                            color: selectedTab == index
                                ? const Color(0x664A8BC5)
                                : Colors.white.withOpacity(0.07),
                            borderRadius: BorderRadius.circular(15),
                            border: Border.all(
                              color: Colors.white24,
                            ),
                          ),
                          child: Center(
                            child: Text(
                              tabs[index],
                              style: const TextStyle(
                                color: Colors.white,
                                fontSize: 12,
                              ),
                            ),
                          ),
                        ),
                      );
                    },
                  ),
                ),

                Expanded(
                  child: Center(
                    child: Padding(
                      padding: const EdgeInsets.all(25),
                      child: ClipRRect(
                        borderRadius: BorderRadius.circular(30),
                        child: BackdropFilter(
                          filter: ImageFilter.blur(
                            sigmaX: 15,
                            sigmaY: 15,
                          ),
                          child: Container(
                            width: double.infinity,
                            padding: const EdgeInsets.all(25),
                            decoration: BoxDecoration(
                              color: Colors.white.withOpacity(0.08),
                              borderRadius: BorderRadius.circular(30),
                              border: Border.all(
                                color: Colors.white24,
                              ),
                            ),
                            child: Column(
                              mainAxisSize: MainAxisSize.min,
                              children: [
                                const Icon(
                                  Icons.language,
                                  size: 65,
                                  color: Color(0xFF9CDFFF),
                                ),
                                const SizedBox(height: 20),
                                Text(
                                  currentPage,
                                  textAlign: TextAlign.center,
                                  style: const TextStyle(
                                    fontSize: 23,
                                    fontWeight: FontWeight.bold,
                                  ),
                                ),
                                const SizedBox(height: 12),
                                Text(
                                  privateMode
                                      ? 'Режим инкогнито включён'
                                      : 'Добро пожаловать в NEXUS',
                                  style: const TextStyle(
                                    color: Colors.white60,
                                  ),
                                  textAlign: TextAlign.center,
                                ),
                              ],
                            ),
                          ),
                        ),
                      ),
                    ),
                  ),
                ),

                Container(
                  padding: const EdgeInsets.symmetric(
                    horizontal: 22,
                    vertical: 15,
                  ),
                  decoration: BoxDecoration(
                    color: Colors.white.withOpacity(0.06),
                    border: const Border(
                      top: BorderSide(color: Colors.white12),
                    ),
                  ),
                  child: Row(
                    mainAxisAlignment:
                        MainAxisAlignment.spaceAround,
                    children: [
                      IconButton(
                        onPressed: () {
                          setState(() {
                            currentPage = 'Твой интернет. Без границ.';
                          });
                        },
                        icon: const Icon(Icons.home_outlined),
                      ),
                      IconButton(
                        onPressed: () {},
                        icon: const Icon(Icons.bookmark_border),
                      ),
                      IconButton(
                        onPressed: () {
                          setState(() => adBlock = !adBlock);
                        },
                        icon: Icon(
                          adBlock
                              ? Icons.shield
                              : Icons.shield_outlined,
                          color: adBlock
                              ? const Color(0xFF9CDFFF)
                              : Colors.white,
                        ),
                      ),
                      IconButton(
                        onPressed: addTab,
                        icon: const Icon(Icons.tab),
                      ),
                    ],
                  ),
                ),
              ],
            ),
          ),
        ],
      ),
    );
  }
}
