# libs/asio/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| any_completion_executor.test | RUN | 0.580978 | 3.465182 | 2.907281 | 0.001981 | 0.001928 | 0.001894 |
| any_completion_executor_select.test | RUN | 0.596239 | 3.461110 | 3.050485 | 0.001942 | 0.001972 | 0.001718 |
| any_completion_handler.test | RUN | 0.592968 | 3.200907 | 2.684863 | 0.001332 | 0.001315 | 0.001251 |
| any_completion_handler_select.test | RUN | 0.614909 | 3.280405 | 2.867899 | 0.001497 | 0.001393 | 0.001291 |
| any_io_executor.test | RUN | 0.599808 | 3.717707 | 3.110058 | 0.001771 | 0.001978 | 0.001948 |
| any_io_executor_select.test | RUN | 0.613752 | 3.625601 | 3.301068 | 0.001582 | 0.002122 | 0.001781 |
| append.test | RUN | 0.518244 | 2.960446 | 2.386582 | 0.001272 | 0.001712 | 0.001298 |
| append_select.test | RUN | 0.520283 | 3.064056 | 2.362008 | 0.001300 | 0.001415 | 0.001294 |
| as_tuple.test | RUN | 0.684006 | 3.624528 | 3.321715 | 0.001510 | 0.001690 | 0.001335 |
| as_tuple_select.test | RUN | 0.690966 | 3.568768 | 3.297054 | 0.001400 | 0.001462 | 0.001178 |
| associated_allocator.test | LINK | 0.130528 | 0.293590 | 0.358216 | — | — | — |
| associated_allocator_select.test | LINK | 0.131188 | 0.296220 | 0.348860 | — | — | — |
| associated_cancellation_slot.test | LINK | 0.143206 | 0.317534 | 0.386920 | — | — | — |
| associated_cancellation_slot_select.test | LINK | 0.141059 | 0.319388 | 0.403599 | — | — | — |
| associated_executor.test | LINK | 0.209680 | 0.551862 | 0.628750 | — | — | — |
| associated_executor_select.test | LINK | 0.209069 | 0.555781 | 0.631620 | — | — | — |
| associated_immediate_executor.test | LINK | 0.190076 | 0.509611 | 0.581246 | — | — | — |
| associated_immediate_executor_select.test | LINK | 0.191834 | 0.512516 | 0.563838 | — | — | — |
| associator.test | LINK | 0.103869 | 0.237546 | 0.291897 | — | — | — |
| associator_select.test | LINK | 0.104546 | 0.240312 | 0.292608 | — | — | — |
| awaitable.test | LINK | 0.103053 | 0.244010 | 0.293009 | — | — | — |
| awaitable_select.test | LINK | 0.102527 | 0.242362 | 0.286861 | — | — | — |
| basic_datagram_socket.test | LINK | 0.332911 | 0.777068 | 1.075131 | — | — | — |
| basic_datagram_socket_select.test | LINK | 0.336319 | 0.787810 | 1.096596 | — | — | — |
| basic_deadline_timer.test | LINK | 0.390340 | 0.918444 | 1.236336 | — | — | — |
| basic_deadline_timer_select.test | LINK | 0.393996 | 0.928710 | 1.251118 | — | — | — |
| basic_file.test | LINK | 0.104607 | 0.240424 | 0.282309 | — | — | — |
| basic_file_select.test | LINK | 0.101141 | 0.242500 | 0.281151 | — | — | — |
| basic_random_access_file.test | LINK | 0.104180 | 0.236368 | 0.281968 | — | — | — |
| basic_random_access_file_select.test | LINK | 0.103812 | 0.241181 | 0.294113 | — | — | — |
| basic_raw_socket.test | LINK | 0.328868 | 0.787884 | 1.095433 | — | — | — |
| basic_raw_socket_select.test | LINK | 0.337177 | 0.799878 | 1.100264 | — | — | — |
| basic_readable_pipe.test | LINK | 0.317645 | 0.744838 | 0.936827 | — | — | — |
| basic_readable_pipe_select.test | LINK | 0.328960 | 0.791013 | 1.150659 | — | — | — |
| basic_seq_packet_socket.test | LINK | 0.330842 | 0.776955 | 1.093853 | — | — | — |
| basic_seq_packet_socket_select.test | LINK | 0.333542 | 0.798097 | 1.105407 | — | — | — |
| basic_signal_set.test | LINK | 0.305440 | 0.716111 | 0.857356 | — | — | — |
| basic_signal_set_select.test | LINK | 0.316301 | 0.763857 | 1.056034 | — | — | — |
| basic_socket_acceptor.test | LINK | 0.336038 | 0.771590 | 1.089454 | — | — | — |
| basic_socket_acceptor_select.test | LINK | 0.341351 | 0.789446 | 1.112356 | — | — | — |
| basic_stream_file.test | LINK | 0.105058 | 0.245693 | 0.287598 | — | — | — |
| basic_stream_file_select.test | LINK | 0.105202 | 0.247250 | 0.285322 | — | — | — |
| basic_stream_socket.test | LINK | 0.335542 | 0.780369 | 1.070714 | — | — | — |
| basic_stream_socket_select.test | LINK | 0.339992 | 0.789408 | 1.111338 | — | — | — |
| basic_streambuf.test | LINK | 0.156054 | 0.350680 | 0.421117 | — | — | — |
| basic_streambuf_select.test | LINK | 0.159831 | 0.349646 | 0.416518 | — | — | — |
| basic_waitable_timer.test | LINK | 0.311817 | 0.731662 | 1.012706 | — | — | — |
| basic_waitable_timer_select.test | LINK | 0.319579 | 0.743552 | 1.026891 | — | — | — |
| basic_writable_pipe.test | LINK | 0.319932 | 0.732962 | 0.942584 | — | — | — |
| basic_writable_pipe_select.test | LINK | 0.329324 | 0.786823 | 1.149416 | — | — | — |
| bind_allocator.test | RUN | 0.559231 | 3.003478 | 2.535176 | 0.002086 | 0.001800 | 0.001213 |
| bind_allocator_select.test | RUN | 0.574174 | 3.041253 | 2.514027 | 0.001636 | 0.001778 | 0.001569 |
| bind_cancellation_slot.test | RUN | 0.575428 | 3.044435 | 2.654776 | 0.000966 | 0.000990 | 0.000882 |
| bind_cancellation_slot_select.test | RUN | 0.589788 | 3.075553 | 2.480290 | 0.000972 | 0.001033 | 0.000888 |
| bind_executor.test | RUN | 0.385245 | 2.096306 | 1.625920 | 0.001706 | 0.001650 | 0.001532 |
| bind_executor_select.test | RUN | 0.394724 | 2.109206 | 1.610568 | 0.001425 | 0.001564 | 0.001356 |
| bind_immediate_executor.test | RUN | 0.289106 | 1.714124 | 1.033099 | 0.000928 | 0.000959 | 0.000841 |
| bind_immediate_executor_select.test | RUN | 0.301277 | 1.667173 | 1.126516 | 0.000979 | 0.000974 | 0.000849 |
| buffer.test | RUN | 0.187550 | 0.709945 | 0.605914 | 0.000938 | 0.000996 | 0.000833 |
| buffer_select.test | RUN | 0.186804 | 0.695622 | 0.600662 | 0.000966 | 0.000886 | 0.000838 |
| buffer_registration.test | LINK | 0.132572 | 0.347809 | 0.354362 | — | — | — |
| buffer_registration_select.test | LINK | 0.132260 | 0.347502 | 0.351065 | — | — | — |
| buffered_read_stream.test | RUN | 0.673569 | 4.724924 | 3.567189 | 0.001294 | 0.001608 | 0.001564 |
| buffered_read_stream_select.test | RUN | 0.683971 | 4.691073 | 3.557091 | 0.001257 | 0.001833 | 0.001394 |
| buffered_stream.test | RUN | 0.976164 | 7.365755 | 6.511893 | 0.001842 | 0.001829 | 0.001508 |
| buffered_stream_select.test | RUN | 1.027745 | 7.403328 | 6.338697 | 0.001850 | 0.001832 | 0.001419 |
| buffered_write_stream.test | RUN | 1.154994 | 6.333185 | 5.575261 | 0.001779 | 0.001684 | 0.001393 |
| buffered_write_stream_select.test | RUN | 1.165148 | 6.385029 | 5.414700 | 0.001574 | 0.001804 | 0.001406 |
| buffers_iterator.test | RUN | 0.278518 | 0.565026 | 0.868642 | 0.001291 | 0.001409 | 0.001082 |
| buffers_iterator_select.test | RUN | 0.281413 | 0.568463 | 0.866424 | 0.001193 | 0.001396 | 0.001075 |
| cancel_after.test | RUN | 0.908950 | 4.992949 | 4.048684 | 0.003805 | 0.003624 | 0.002486 |
| cancel_after_select.test | RUN | 0.923878 | 4.911172 | 4.066176 | 0.003968 | 0.003586 | 0.002298 |
| cancel_at.test | RUN | 0.823024 | 4.447643 | 4.043174 | 0.003400 | 0.003277 | 0.002176 |
| cancel_at_select.test | RUN | 0.814922 | 4.385931 | 3.995746 | 0.003164 | 0.003401 | 0.002104 |
| cancellation_signal.test | LINK | 0.093830 | 0.206883 | 0.273268 | — | — | — |
| cancellation_signal_select.test | LINK | 0.098376 | 0.203743 | 0.376972 | — | — | — |
| cancellation_state.test | LINK | 0.096556 | 0.203994 | 0.359359 | — | — | — |
| cancellation_state_select.test | LINK | 0.138550 | 0.206537 | 0.371697 | — | — | — |
| cancellation_type.test | LINK | 0.105138 | 0.162733 | 0.286672 | — | — | — |
| cancellation_type_select.test | LINK | 0.106408 | 0.160768 | 0.285947 | — | — | — |
| co_composed.test | RUN | 0.109599 | 0.161666 | 0.285294 | 0.001262 | 0.000911 | 0.001103 |
| co_composed_select.test | RUN | 0.106683 | 0.161338 | 0.286583 | 0.001432 | 0.001265 | 0.001086 |
| co_spawn.test | LINK | 0.108054 | 0.241601 | 0.283070 | — | — | — |
| co_spawn_select.test | LINK | 0.107732 | 0.240575 | 0.296374 | — | — | — |
| completion_condition.test | LINK | 0.140470 | 0.378033 | 0.385318 | — | — | — |
| completion_condition_select.test | LINK | 0.137055 | 0.375443 | 0.387854 | — | — | — |
| compose.test | RUN | 0.711993 | 3.760435 | 3.287834 | 0.001880 | 0.001797 | 0.001672 |
| compose_select.test | RUN | 0.720162 | 3.743978 | 3.206381 | 0.001683 | 0.001958 | 0.001316 |
| composed.test | RUN | 0.708892 | 3.739670 | 3.193438 | 0.001478 | 0.001567 | 0.001295 |
| composed_select.test | RUN | 0.673331 | 3.713444 | 3.201981 | 0.001529 | 0.001373 | 0.001364 |
| config.test | RUN | 0.344186 | 2.438003 | 1.401717 | 0.001424 | 0.001307 | 0.001178 |
| config_select.test | RUN | 0.371323 | 2.531085 | 1.705124 | 0.001372 | 0.001316 | 0.001324 |
| connect.test | LINK | 1.293312 | 7.978534 | 6.859202 | — | — | — |
| connect_select.test | LINK | 1.285483 | 7.992305 | 6.822031 | — | — | — |
| connect_pipe.test | RUN | 0.591278 | 3.015434 | 2.524432 | 0.001388 | 0.001506 | 0.001170 |
| connect_pipe_select.test | RUN | 0.613545 | 3.150740 | 2.721195 | 0.001311 | 0.001434 | 0.001363 |
| consign.test | RUN | 0.509601 | 2.943628 | 2.349862 | 0.001610 | 0.001440 | 0.001247 |
| consign_select.test | RUN | 0.515454 | 3.015603 | 2.338234 | 0.001214 | 0.001276 | 0.001244 |
| coroutine.test | LINK | 0.112680 | 0.283463 | 0.324452 | — | — | — |
| coroutine_select.test | LINK | 0.110609 | 0.285707 | 0.329533 | — | — | — |
| deadline_timer.test | RUN | 0.762655 | 3.935892 | 3.344342 | 0.002752 | 0.003286 | 0.002920 |
| deadline_timer_select.test | RUN | 0.772480 | 3.888994 | 3.344791 | 0.002815 | 0.002444 | 0.002523 |
| deferred.test | RUN | 0.117385 | 0.257107 | 0.320900 | 0.001399 | 0.001304 | 0.001142 |
| deferred_select.test | RUN | 0.115104 | 0.263485 | 0.314380 | 0.001230 | 0.001462 | 0.001032 |
| detached.test | LINK | 0.131882 | 0.293810 | 0.351272 | — | — | — |
| detached_select.test | LINK | 0.132877 | 0.292125 | 0.354440 | — | — | — |
| disposition.test | RUN | 0.174125 | 0.716542 | 0.653608 | 0.000980 | 0.001340 | 0.001401 |
| disposition_select.test | RUN | 0.174324 | 0.703369 | 0.665969 | 0.000992 | 0.001469 | 0.001276 |
| error.test | RUN | 0.116718 | 0.685572 | 0.600370 | 0.000972 | 0.001360 | 0.001226 |
| error_select.test | RUN | 0.115028 | 0.684007 | 0.577970 | 0.000894 | 0.001470 | 0.001108 |
| file_base.test | LINK | 0.145289 | 0.564080 | 0.615666 | — | — | — |
| file_base_select.test | LINK | 0.143409 | 0.566752 | 0.522080 | — | — | — |
| fwd_first.test | LINK | 0.331415 | 0.938385 | 1.130686 | — | — | — |
| fwd_last.test | LINK | 0.330759 | 0.837107 | 1.112409 | — | — | — |
| generic_basic_endpoint.test | LINK | 0.124256 | 0.330127 | 0.409735 | — | — | — |
| generic_basic_endpoint_select.test | LINK | 0.121734 | 0.327442 | 0.403465 | — | — | — |
| generic_datagram_protocol.test | LINK | 0.561156 | 3.062413 | 2.380471 | — | — | — |
| generic_datagram_protocol_select.test | LINK | 0.550182 | 3.164426 | 2.344495 | — | — | — |
| generic_raw_protocol.test | LINK | 0.561347 | 3.046578 | 2.373227 | — | — | — |
| generic_raw_protocol_select.test | LINK | 0.550826 | 3.143298 | 2.350132 | — | — | — |
| generic_seq_packet_protocol.test | LINK | 0.486060 | 2.605836 | 2.061325 | — | — | — |
| generic_seq_packet_protocol_select.test | LINK | 0.481287 | 2.637945 | 2.024538 | — | — | — |
| generic_stream_protocol.test | LINK | 0.516993 | 2.817973 | 2.175369 | — | — | — |
| generic_stream_protocol_select.test | LINK | 0.509771 | 2.877896 | 2.185845 | — | — | — |
| high_resolution_timer.test | LINK | 0.211049 | 0.491398 | 0.627913 | — | — | — |
| high_resolution_timer_select.test | LINK | 0.214483 | 0.503745 | 0.645450 | — | — | — |
| immediate.test | LINK | 0.142662 | 0.378814 | 0.395748 | — | — | — |
| immediate_select.test | LINK | 0.141064 | 0.377420 | 0.393048 | — | — | — |
| inline_executor.test | RUN | 0.177581 | 0.590848 | 0.594113 | 0.000951 | 0.001004 | 0.000875 |
| inline_executor_select.test | RUN | 0.177610 | 0.589567 | 0.588499 | 0.000973 | 0.001039 | 0.000841 |
| inline_or_executor.test | RUN | 0.308492 | 1.795048 | 1.192853 | 0.000928 | 0.001072 | 0.000910 |
| inline_or_executor_select.test | RUN | 0.316412 | 1.840040 | 1.282164 | 0.000899 | 0.001030 | 0.000863 |
| io_context.test | RUN | 0.457744 | 2.748770 | 2.071223 | 0.001978 | 0.002130 | 0.001844 |
| io_context_select.test | RUN | 0.466293 | 2.700615 | 2.073022 | 0.001706 | 0.001955 | 0.001829 |
| io_context_strand.test | RUN | 0.424443 | 2.295075 | 1.802710 | 0.001744 | 0.001617 | 0.001709 |
| io_context_strand_select.test | RUN | 0.427702 | 2.278376 | 1.782554 | 0.001547 | 0.001565 | 0.001582 |
| ip_address.test | LINK | 0.148827 | 0.515234 | 0.647705 | — | — | — |
| ip_address_select.test | LINK | 0.146413 | 0.515058 | 0.678457 | — | — | — |
| ip_address_v4.test | LINK | 0.150470 | 0.545264 | 0.906571 | — | — | — |
| ip_address_v4_select.test | LINK | 0.149574 | 0.544082 | 0.900696 | — | — | — |
| ip_address_v6.test | LINK | 0.189000 | 0.721071 | 1.107432 | — | — | — |
| ip_address_v6_select.test | LINK | 0.188445 | 0.720576 | 1.101940 | — | — | — |
| ip_basic_endpoint.test | LINK | 0.127937 | 0.341570 | 0.700228 | — | — | — |
| ip_basic_endpoint_select.test | LINK | 0.127779 | 0.343275 | 0.696215 | — | — | — |
| ip_basic_resolver.test | LINK | 0.213002 | 0.490533 | 1.049273 | — | — | — |
| ip_basic_resolver_select.test | LINK | 0.215712 | 0.503154 | 1.067782 | — | — | — |
| ip_basic_resolver_entry.test | LINK | 0.071156 | 0.160171 | 0.296776 | — | — | — |
| ip_basic_resolver_entry_select.test | LINK | 0.071138 | 0.158491 | 0.295031 | — | — | — |
| ip_basic_resolver_iterator.test | LINK | 0.134450 | 0.485814 | 0.677831 | — | — | — |
| ip_basic_resolver_iterator_select.test | LINK | 0.128222 | 0.495717 | 0.669967 | — | — | — |
| ip_basic_resolver_query.test | LINK | 0.121912 | 0.319742 | 0.651626 | — | — | — |
| ip_basic_resolver_query_select.test | LINK | 0.120578 | 0.479851 | 0.650682 | — | — | — |
| ip_host_name.test | RUN | 0.131289 | 0.653966 | 0.736357 | 0.000848 | 0.001255 | 0.001278 |
| ip_host_name_select.test | RUN | 0.132366 | 0.651007 | 0.731725 | 0.000947 | 0.001419 | 0.001114 |
| ip_icmp.test | RUN | 0.700935 | 6.354695 | 4.992310 | 0.001091 | 0.001727 | 0.001105 |
| ip_icmp_select.test | RUN | 0.693601 | 6.566440 | 4.844655 | 0.000954 | 0.001579 | 0.001145 |
| ip_multicast.test | RUN | 0.404979 | 3.192508 | 2.771577 | 0.001071 | 0.001560 | 0.001349 |
| ip_multicast_select.test | RUN | 0.416501 | 3.143901 | 2.713873 | 0.001016 | 0.001394 | 0.001207 |
| ip_resolver_query_base.test | LINK | 0.082337 | 0.263911 | 0.310289 | — | — | — |
| ip_resolver_query_base_select.test | LINK | 0.082231 | 0.263230 | 0.304263 | — | — | — |
| ip_tcp.test | RUN | 1.058773 | 9.474799 | 7.666394 | 0.001259 | 0.001952 | 0.001909 |
| ip_tcp_select.test | RUN | 1.048171 | 9.768648 | 7.456899 | 0.001254 | 0.001815 | 0.001754 |
| ip_udp.test | RUN | 0.750688 | 6.731450 | 5.238389 | 0.001156 | 0.001715 | 0.001319 |
| ip_udp_select.test | RUN | 0.740791 | 6.910590 | 5.088438 | 0.001103 | 0.001461 | 0.001404 |
| ip_unicast.test | RUN | 0.356939 | 2.900640 | 2.457298 | 0.000983 | 0.001656 | 0.001283 |
| ip_unicast_select.test | RUN | 0.359434 | 2.945035 | 2.426978 | 0.000981 | 0.001539 | 0.001373 |
| ip_v6_only.test | RUN | 0.376664 | 2.935525 | 2.534109 | 0.001030 | 0.001406 | 0.001360 |
| ip_v6_only_select.test | RUN | 0.382152 | 3.041305 | 2.509880 | 0.001071 | 0.001416 | 0.001261 |
| is_read_buffered.test | RUN | 0.247527 | 0.871735 | 1.309700 | 0.000900 | 0.001285 | 0.001137 |
| is_read_buffered_select.test | RUN | 0.253022 | 0.894825 | 1.336212 | 0.000847 | 0.001201 | 0.001199 |
| is_write_buffered.test | RUN | 0.247476 | 0.879350 | 1.269311 | 0.000887 | 0.001486 | 0.001042 |
| is_write_buffered_select.test | RUN | 0.250137 | 0.899890 | 1.285206 | 0.000910 | 0.001290 | 0.001212 |
| local_basic_endpoint.test | LINK | 0.121767 | 0.487941 | 0.663651 | — | — | — |
| local_basic_endpoint_select.test | LINK | 0.119849 | 0.484601 | 0.663452 | — | — | — |
| local_connect_pair.test | LINK | 0.341937 | 2.941181 | 2.309192 | — | — | — |
| local_connect_pair_select.test | LINK | 0.349260 | 2.922668 | 2.274764 | — | — | — |
| local_datagram_protocol.test | LINK | 0.474970 | 3.868221 | 3.234900 | — | — | — |
| local_datagram_protocol_select.test | LINK | 0.473095 | 3.881906 | 3.141628 | — | — | — |
| local_seq_packet_protocol.test | LINK | 0.486589 | 3.786773 | 3.218093 | — | — | — |
| local_seq_packet_protocol_select.test | LINK | 0.479867 | 3.851438 | 3.208003 | — | — | — |
| local_stream_protocol.test | LINK | 0.444585 | 3.626304 | 3.051940 | — | — | — |
| local_stream_protocol_select.test | LINK | 0.447886 | 3.637652 | 2.997035 | — | — | — |
| placeholders.test | LINK | 0.076844 | 0.267743 | 0.320824 | — | — | — |
| placeholders_select.test | LINK | 0.075340 | 0.263253 | 0.317365 | — | — | — |
| posix_basic_descriptor.test | LINK | 0.214411 | 0.742686 | 0.969696 | — | — | — |
| posix_basic_descriptor_select.test | LINK | 0.223328 | 0.785049 | 1.168438 | — | — | — |
| posix_basic_stream_descriptor.test | LINK | 0.215598 | 0.735215 | 0.954480 | — | — | — |
| posix_basic_stream_descriptor_select.test | LINK | 0.221826 | 0.785001 | 1.160479 | — | — | — |
| posix_descriptor_base.test | LINK | 0.084274 | 0.272867 | 0.308763 | — | — | — |
| posix_descriptor_base_select.test | LINK | 0.084103 | 0.278774 | 0.310570 | — | — | — |
| posix_stream_descriptor.test | LINK | 0.455071 | 3.620561 | 3.014885 | — | — | — |
| posix_stream_descriptor_select.test | LINK | 0.460619 | 3.710347 | 3.063780 | — | — | — |
| prepend.test | RUN | 0.438851 | 2.937920 | 2.382148 | 0.001343 | 0.001374 | 0.001214 |
| prepend_select.test | RUN | 0.440865 | 2.987515 | 2.362770 | 0.001168 | 0.001296 | 0.001148 |
| random_access_file.test | LINK | 0.291305 | 0.662175 | 0.770217 | — | — | — |
| random_access_file_select.test | LINK | 0.308132 | 0.715633 | 0.971321 | — | — | — |
| read.test | RUN | 2.794908 | 18.483771 | 14.120957 | 0.001873 | 0.001962 | 0.001774 |
| read_select.test | RUN | 2.779959 | 18.614101 | 14.332501 | 0.001736 | 0.001911 | 0.001854 |
| read_at.test | RUN | 2.765611 | 24.340877 | 18.786297 | 0.002234 | 0.002712 | 0.002226 |
| read_at_select.test | RUN | 2.748146 | 24.276196 | 18.840152 | 0.002014 | 0.002620 | 0.002152 |
| read_until.test | RUN | 1.142778 | 7.211317 | 5.353604 | 0.001693 | 0.001567 | 0.001417 |
| read_until_select.test | RUN | 1.153998 | 7.314987 | 5.539237 | 0.001551 | 0.001474 | 0.001471 |
| readable_pipe.test | LINK | 0.530906 | 3.035850 | 2.406410 | — | — | — |
| readable_pipe_select.test | LINK | 0.551114 | 3.161498 | 2.557435 | — | — | — |
| recycling_allocator.test | RUN | 0.156740 | 0.423712 | 0.466387 | 0.001380 | 0.001342 | 0.001353 |
| recycling_allocator_select.test | RUN | 0.156729 | 0.422936 | 0.473820 | 0.001295 | 0.001308 | 0.001389 |
| redirect_disposition.test | LINK | 0.719547 | 4.238825 | 3.630344 | — | — | — |
| redirect_disposition_select.test | LINK | 0.732303 | 4.194913 | 3.636668 | — | — | — |
| redirect_error.test | LINK | 0.644048 | 3.518719 | 3.176240 | — | — | — |
| redirect_error_select.test | LINK | 0.653691 | 3.446690 | 3.173775 | — | — | — |
| registered_buffer.test | LINK | 0.154465 | 0.340230 | 0.417837 | — | — | — |
| registered_buffer_select.test | LINK | 0.151990 | 0.335668 | 0.429155 | — | — | — |
| signal_set.test | RUN | 0.519219 | 2.928430 | 2.288296 | 0.001033 | 0.001415 | 0.001423 |
| signal_set_select.test | RUN | 0.547149 | 3.063693 | 2.518683 | 0.001363 | 0.001487 | 0.001420 |
| signal_set_base.test | LINK | 0.120384 | 0.269445 | 0.308887 | — | — | — |
| signal_set_base_select.test | LINK | 0.118729 | 0.268586 | 0.308964 | — | — | — |
| socket_base.test | RUN | 0.723298 | 4.305397 | 3.400589 | 0.001623 | 0.001387 | 0.001532 |
| socket_base_select.test | RUN | 0.729007 | 4.220980 | 3.378713 | 0.001316 | 0.001546 | 0.001540 |
| spawn.test | RUN | 1.153459 | 7.198673 | 5.975133 | 0.001460 | 0.001729 | 0.001709 |
| spawn_select.test | RUN | 1.163561 | 7.172812 | 5.946630 | 0.001527 | 0.001695 | 0.001545 |
| static_thread_pool.test | RUN | 0.281578 | 0.671213 | 0.764540 | 0.001445 | 0.001216 | 0.001388 |
| static_thread_pool_select.test | RUN | 0.290300 | 0.701313 | 0.964073 | 0.001237 | 0.001444 | 0.001305 |
| steady_timer.test | LINK | 0.312141 | 0.720391 | 1.096627 | — | — | — |
| steady_timer_select.test | LINK | 0.311726 | 0.750795 | 1.128693 | — | — | — |
| strand.test | RUN | 0.713840 | 4.037043 | 3.579098 | 0.002004 | 0.002285 | 0.001997 |
| strand_select.test | RUN | 0.725293 | 3.956034 | 3.549842 | 0.002097 | 0.002301 | 0.001732 |
| stream_file.test | LINK | 0.292624 | 0.670252 | 0.838225 | — | — | — |
| stream_file_select.test | LINK | 0.301626 | 0.603682 | 1.029383 | — | — | — |
| streambuf.test | RUN | 0.185760 | 0.372222 | 0.561760 | 0.000873 | 0.001000 | 0.001380 |
| streambuf_select.test | RUN | 0.170888 | 0.373571 | 0.551893 | 0.000875 | 0.000999 | 0.000881 |
| system_timer.test | LINK | 0.456065 | 2.563482 | 2.092004 | — | — | — |
| system_timer_select.test | LINK | 0.457455 | 2.543633 | 2.050658 | — | — | — |
| system_context.test | LINK | 0.189923 | 0.435907 | 0.469267 | — | — | — |
| system_context_select.test | LINK | 0.196556 | 0.463587 | 0.602823 | — | — | — |
| system_executor.test | LINK | 0.261616 | 1.446369 | 0.970943 | — | — | — |
| system_executor_select.test | LINK | 0.268635 | 1.418792 | 1.075112 | — | — | — |
| this_coro.test | LINK | 0.078888 | 0.160069 | 0.186658 | — | — | — |
| this_coro_select.test | LINK | 0.079086 | 0.162802 | 0.186504 | — | — | — |
| thread_pool.test | RUN | 0.312212 | 1.856314 | 1.268389 | 0.001644 | 0.001749 | 0.001639 |
| thread_pool_select.test | RUN | 0.318965 | 1.889033 | 1.360215 | 0.001494 | 0.001688 | 0.001672 |
| time_traits.test | LINK | 0.159356 | 0.381342 | 0.385963 | — | — | — |
| time_traits_select.test | LINK | 0.157923 | 0.473565 | 0.380593 | — | — | — |
| ts_buffer.test | LINK | 0.152358 | 0.569412 | 0.407207 | — | — | — |
| ts_buffer_select.test | LINK | 0.152393 | 0.559722 | 0.404513 | — | — | — |
| ts_executor.test | LINK | 0.223383 | 0.798469 | 0.648803 | — | — | — |
| ts_executor_select.test | LINK | 0.232960 | 0.837188 | 0.772906 | — | — | — |
| ts_internet.test | LINK | 0.241593 | 0.871494 | 1.062762 | — | — | — |
| ts_internet_select.test | LINK | 0.244908 | 0.888173 | 1.020456 | — | — | — |
| ts_io_context.test | LINK | 0.195435 | 0.677005 | 0.772896 | — | — | — |
| ts_io_context_select.test | LINK | 0.206354 | 0.703795 | 0.971927 | — | — | — |
| ts_net.test | LINK | 0.285934 | 1.035390 | 1.569393 | — | — | — |
| ts_net_select.test | LINK | 0.298798 | 1.059602 | 1.599419 | — | — | — |
| ts_netfwd.test | LINK | 0.287480 | 1.062084 | 1.569678 | — | — | — |
| ts_netfwd_select.test | LINK | 0.293256 | 1.070446 | 1.598194 | — | — | — |
| ts_socket.test | LINK | 0.235613 | 0.813817 | 1.197960 | — | — | — |
| ts_socket_select.test | LINK | 0.240678 | 0.850308 | 1.211768 | — | — | — |
| ts_timer.test | LINK | 0.213772 | 0.725334 | 1.046477 | — | — | — |
| ts_timer_select.test | LINK | 0.216677 | 0.745496 | 1.062943 | — | — | — |
| use_awaitable.test | LINK | 0.072774 | 0.244403 | 0.293676 | — | — | — |
| use_awaitable_select.test | LINK | 0.070896 | 0.243359 | 0.295314 | — | — | — |
| wait_traits.test | LINK | 0.072434 | 0.240509 | 0.290886 | — | — | — |
| wait_traits_select.test | LINK | 0.070759 | 0.242749 | 0.298558 | — | — | — |
| windows_basic_object_handle.test | LINK | 0.071920 | 0.242133 | 0.298913 | — | — | — |
| windows_basic_object_handle_select.test | LINK | 0.071265 | 0.243287 | 0.300993 | — | — | — |
| windows_basic_overlapped_handle.test | LINK | 0.072952 | 0.239666 | 0.296084 | — | — | — |
| windows_basic_overlapped_handle_select.test | LINK | 0.071727 | 0.243794 | 0.298596 | — | — | — |
| windows_basic_random_access_handle.test | LINK | 0.071549 | 0.242529 | 0.295524 | — | — | — |
| windows_basic_random_access_handle_select.test | LINK | 0.071514 | 0.240631 | 0.297471 | — | — | — |
| windows_basic_stream_handle.test | LINK | 0.072049 | 0.243910 | 0.297921 | — | — | — |
| windows_basic_stream_handle_select.test | LINK | 0.071874 | 0.244123 | 0.299605 | — | — | — |
| windows_object_handle.test | LINK | 0.199612 | 0.668465 | 0.788320 | — | — | — |
| windows_object_handle_select.test | LINK | 0.205081 | 0.707393 | 0.990514 | — | — | — |
| windows_overlapped_ptr.test | LINK | 0.208712 | 0.709963 | 0.865425 | — | — | — |
| windows_overlapped_ptr_select.test | LINK | 0.215591 | 0.753424 | 1.071266 | — | — | — |
| windows_random_access_handle.test | LINK | 0.199873 | 0.667586 | 0.782665 | — | — | — |
| windows_random_access_handle_select.test | LINK | 0.208757 | 0.713179 | 0.990617 | — | — | — |
| windows_stream_handle.test | LINK | 0.202054 | 0.663902 | 0.789468 | — | — | — |
| windows_stream_handle_select.test | LINK | 0.207159 | 0.712946 | 0.995825 | — | — | — |
| writable_pipe.test | LINK | 0.372783 | 2.940620 | 2.530577 | — | — | — |
| writable_pipe_select.test | LINK | 0.382401 | 3.088721 | 2.648450 | — | — | — |
| write.test | RUN | 2.702494 | 15.437513 | 14.130989 | 0.002234 | 0.002050 | 0.001820 |
| write_select.test | RUN | 2.698588 | 15.590470 | 14.229922 | 0.001552 | 0.002020 | 0.001854 |
| write_at.test | RUN | 2.710995 | 20.626685 | 17.878286 | 0.001907 | 0.002128 | 0.002006 |
| write_at_select.test | RUN | 2.725025 | 20.718591 | 18.019808 | 0.002032 | 0.002234 | 0.001962 |
| any_executor.test | RUN | 0.849163 | 6.781951 | 5.705375 | 0.001954 | 0.002132 | 0.001885 |
| blocking.test | RUN | 1.560782 | 9.092162 | 11.551313 | 0.003333 | 0.003231 | 0.003345 |
| blocking_adaptation.test | RUN | 0.768727 | 3.770368 | 5.118517 | 0.002061 | 0.002359 | 0.002234 |
| context_as.test | RUN | 0.442618 | 2.703693 | 1.762651 | 0.001508 | 0.001400 | 0.001546 |
| executor.test | RUN | 0.112060 | 0.253577 | 0.303959 | 0.001197 | 0.001274 | 0.001362 |
| inline_exception_handling.test | RUN | 1.405150 | 8.358399 | 11.495122 | 0.002335 | 0.002318 | 0.002459 |
| invocable_archetype.test | RUN | 0.108103 | 0.244583 | 0.313118 | 0.001455 | 0.001290 | 0.001234 |
| mapping.test | RUN | 1.561826 | 8.337677 | 11.632242 | 0.002454 | 0.002406 | 0.002499 |
| outstanding_work.test | RUN | 0.711775 | 3.589970 | 4.999768 | 0.002304 | 0.002166 | 0.002290 |
| prefer_only.test | RUN | 0.248184 | 1.425063 | 1.109047 | 0.001312 | 0.001330 | 0.001301 |
| relationship.test | RUN | 0.581767 | 3.138857 | 4.289138 | 0.001534 | 0.001510 | 0.001570 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.004× | 1.004×, 1.004× | 1.005× |
| clang | 0.993× | 0.996×, 0.990× | 1.007× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1364 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/52910826791).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| any_completion_executor.test | 2 | 0.001211s | 0.001265s | 0.001205s | byte equality observed |
| any_completion_executor_select.test | 2 | 0.001195s | 0.001217s | 0.001161s | byte equality observed |
| any_completion_handler.test | 10 | 0.001003s | 0.001018s | 0.000995s | byte equality observed |
| any_completion_handler_select.test | 10 | 0.000992s | 0.001001s | 0.000984s | byte equality observed |
| any_io_executor.test | 5 | 0.001167s | 0.001168s | 0.001159s | byte equality observed |
| any_io_executor_select.test | 10 | 0.001176s | 0.001154s | 0.001203s | byte equality observed |
| append.test | 10 | 0.000953s | 0.000922s | 0.000938s | byte equality observed |
| append_select.test | 10 | 0.000932s | 0.000914s | 0.000939s | byte equality observed |
| as_tuple.test | 10 | 0.001001s | 0.000980s | 0.001002s | byte equality observed |
| as_tuple_select.test | 10 | 0.000938s | 0.000884s | 0.000947s | byte equality observed |
| bind_allocator.test | 1 | 0.001465s | 0.001433s | 0.001455s | byte equality observed |
| bind_allocator_select.test | 1 | 0.001136s | 0.001057s | 0.001148s | byte equality observed |
| bind_cancellation_slot.test | 10 | 0.000882s | 0.000891s | 0.000877s | byte equality observed |
| bind_cancellation_slot_select.test | 10 | 0.000785s | 0.000784s | 0.000794s | byte equality observed |
| bind_executor.test | 1 | 0.001435s | 0.001473s | 0.001455s | byte equality observed |
| bind_executor_select.test | 1 | 0.001701s | 0.001710s | 0.001636s | byte equality observed |
| bind_immediate_executor.test | 10 | 0.000871s | 0.000886s | 0.000893s | byte equality observed |
| bind_immediate_executor_select.test | 10 | 0.000854s | 0.000862s | 0.000872s | byte equality observed |
| buffer.test | 10 | 0.000830s | 0.000814s | 0.000849s | byte equality observed |
| buffer_select.test | 10 | 0.000807s | 0.000825s | 0.000806s | byte equality observed |
| buffered_read_stream.test | 10 | 0.001009s | 0.001022s | 0.001032s | byte equality observed |
| buffered_read_stream_select.test | 10 | 0.001009s | 0.000980s | 0.000988s | byte equality observed |
| buffered_stream.test | 10 | 0.000984s | 0.001004s | 0.000985s | byte equality observed |
| buffered_stream_select.test | 10 | 0.000988s | 0.000996s | 0.000988s | byte equality observed |
| buffered_write_stream.test | 10 | 0.000998s | 0.000996s | 0.001005s | byte equality observed |
| buffered_write_stream_select.test | 10 | 0.000994s | 0.000971s | 0.000973s | byte equality observed |
| buffers_iterator.test | 10 | 0.000795s | 0.000807s | 0.000792s | byte equality observed |
| buffers_iterator_select.test | 10 | 0.000759s | 0.000770s | 0.000765s | byte equality observed |
| cancel_after.test | 1 | 0.002941s | 0.003178s | 0.003090s | byte equality observed |
| cancel_after_select.test | 1 | 0.002515s | 0.002614s | 0.002486s | byte equality observed |
| cancel_at.test | 1 | 0.003198s | 0.003538s | 0.003261s | byte equality observed |
| cancel_at_select.test | 1 | 0.003127s | 0.003339s | 0.003091s | byte equality observed |
| co_composed.test | 10 | 0.000842s | 0.000823s | 0.000845s | byte equality observed |
| co_composed_select.test | 10 | 0.000774s | 0.000754s | 0.000763s | byte equality observed |
| compose.test | 1 | 0.001449s | 0.001480s | 0.001494s | byte equality observed |
| compose_select.test | 1 | 0.001175s | 0.001181s | 0.001195s | byte equality observed |
| composed.test | 1 | 0.001719s | 0.001693s | 0.001796s | byte equality observed |
| composed_select.test | 1 | 0.001357s | 0.001281s | 0.001339s | byte equality observed |
| config.test | 10 | 0.000891s | 0.000858s | 0.000865s | byte equality observed |
| config_select.test | 10 | 0.000878s | 0.000862s | 0.000841s | byte equality observed |
| connect_pipe.test | 10 | 0.000883s | 0.000889s | 0.000858s | byte equality observed |
| connect_pipe_select.test | 10 | 0.000868s | 0.000855s | 0.000862s | byte equality observed |
| consign.test | 10 | 0.000865s | 0.000858s | 0.000877s | byte equality observed |
| consign_select.test | 10 | 0.000803s | 0.000811s | 0.000819s | byte equality observed |
| deadline_timer.test | 1 | 0.002165s | 0.002135s | 0.002215s | byte equality observed |
| deadline_timer_select.test | 1 | 0.001887s | 0.001858s | 0.001935s | byte equality observed |
| deferred.test | 10 | 0.000801s | 0.000811s | 0.000818s | byte equality observed |
| deferred_select.test | 10 | 0.000730s | 0.000730s | 0.000729s | byte equality observed |
| disposition.test | 10 | 0.000766s | 0.000774s | 0.000780s | byte equality observed |
| disposition_select.test | 10 | 0.000754s | 0.000762s | 0.000765s | byte equality observed |
| error.test | 10 | 0.000742s | 0.000770s | 0.000755s | byte equality observed |
| error_select.test | 10 | 0.000755s | 0.000757s | 0.000745s | byte equality observed |
| inline_executor.test | 10 | 0.000756s | 0.000746s | 0.000771s | byte equality observed |
| inline_executor_select.test | 10 | 0.000750s | 0.000759s | 0.000750s | byte equality observed |
| inline_or_executor.test | 10 | 0.000754s | 0.000767s | 0.000753s | byte equality observed |
| inline_or_executor_select.test | 10 | 0.000760s | 0.000761s | 0.000743s | byte equality observed |
| io_context.test | 1 | 0.001762s | 0.001774s | 0.001772s | byte equality observed |
| io_context_select.test | 1 | 0.002096s | 0.002033s | 0.002207s | byte equality observed |
| io_context_strand.test | 1 | 0.002063s | 0.002022s | 0.002030s | byte equality observed |
| io_context_strand_select.test | 1 | 0.001756s | 0.001731s | 0.001783s | byte equality observed |
| ip_host_name.test | 10 | 0.000823s | 0.000833s | 0.000814s | byte equality observed |
| ip_host_name_select.test | 10 | 0.000730s | 0.000763s | 0.000739s | byte equality observed |
| ip_icmp.test | 10 | 0.000759s | 0.000761s | 0.000734s | byte equality observed |
| ip_icmp_select.test | 10 | 0.000766s | 0.000772s | 0.000732s | byte equality observed |
| ip_multicast.test | 10 | 0.000832s | 0.000826s | 0.000820s | byte equality observed |
| ip_multicast_select.test | 10 | 0.000813s | 0.000800s | 0.000802s | byte equality observed |
| ip_tcp.test | 10 | 0.001023s | 0.001030s | 0.001013s | byte equality observed |
| ip_tcp_select.test | 10 | 0.000983s | 0.000986s | 0.000982s | byte equality observed |
| ip_udp.test | 10 | 0.000846s | 0.000837s | 0.000826s | byte equality observed |
| ip_udp_select.test | 10 | 0.000833s | 0.000827s | 0.000824s | byte equality observed |
| ip_unicast.test | 10 | 0.000795s | 0.000800s | 0.000792s | byte equality observed |
| ip_unicast_select.test | 10 | 0.000791s | 0.000794s | 0.000777s | byte equality observed |
| ip_v6_only.test | 10 | 0.000797s | 0.000798s | 0.000782s | byte equality observed |
| ip_v6_only_select.test | 10 | 0.000784s | 0.000807s | 0.000767s | byte equality observed |
| is_read_buffered.test | 10 | 0.000738s | 0.000736s | 0.000719s | byte equality observed |
| is_read_buffered_select.test | 10 | 0.000740s | 0.000730s | 0.000713s | byte equality observed |
| is_write_buffered.test | 10 | 0.000740s | 0.000730s | 0.000705s | byte equality observed |
| is_write_buffered_select.test | 10 | 0.000740s | 0.000733s | 0.000710s | byte equality observed |
| prepend.test | 10 | 0.000791s | 0.000805s | 0.000779s | byte equality observed |
| prepend_select.test | 10 | 0.000771s | 0.000781s | 0.000766s | byte equality observed |
| read.test | 10 | 0.001086s | 0.001128s | 0.001046s | byte equality observed |
| read_at.test | 10 | 0.001303s | 0.001449s | 0.001294s | byte equality observed |
| read_at_select.test | 10 | 0.001304s | 0.001423s | 0.001281s | byte equality observed |
| read_select.test | 10 | 0.001114s | 0.001151s | 0.001042s | byte equality observed |
| read_until.test | 10 | 0.000965s | 0.000938s | 0.000860s | byte equality observed |
| read_until_select.test | 10 | 0.000968s | 0.000952s | 0.000857s | byte equality observed |
| recycling_allocator.test | 10 | 0.000794s | 0.000832s | 0.000716s | byte equality observed |
| recycling_allocator_select.test | 10 | 0.000800s | 0.000830s | 0.000712s | byte equality observed |
| signal_set.test | 10 | 0.000834s | 0.000849s | 0.000779s | byte equality observed |
| signal_set_select.test | 10 | 0.000817s | 0.000851s | 0.000788s | byte equality observed |
| socket_base.test | 10 | 0.000889s | 0.000897s | 0.000892s | byte equality observed |
| socket_base_select.test | 10 | 0.000891s | 0.000891s | 0.000872s | byte equality observed |
| spawn.test | 10 | 0.000966s | 0.000961s | 0.000975s | byte equality observed |
| spawn_select.test | 10 | 0.000958s | 0.000947s | 0.000956s | byte equality observed |
| static_thread_pool.test | 10 | 0.000791s | 0.000787s | 0.000828s | byte equality observed |
| static_thread_pool_select.test | 10 | 0.000752s | 0.000770s | 0.000753s | byte equality observed |
| strand.test | 1 | 0.001824s | 0.001713s | 0.001673s | byte equality observed |
| strand_select.test | 1 | 0.001426s | 0.001452s | 0.001420s | byte equality observed |
| streambuf.test | 10 | 0.000859s | 0.000861s | 0.000848s | byte equality observed |
| streambuf_select.test | 10 | 0.000846s | 0.000814s | 0.000823s | byte equality observed |
| thread_pool.test | 10 | 0.001560s | 0.001526s | 0.001531s | byte equality observed |
| thread_pool_select.test | 10 | 0.001533s | 0.001547s | 0.001564s | byte equality observed |
| write.test | 10 | 0.001186s | 0.001147s | 0.001156s | byte equality observed |
| write_at.test | 10 | 0.001289s | 0.001279s | 0.001248s | byte equality observed |
| write_at_select.test | 10 | 0.001282s | 0.001274s | 0.001257s | byte equality observed |
| write_select.test | 10 | 0.001182s | 0.001130s | 0.001125s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/52910826791).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
